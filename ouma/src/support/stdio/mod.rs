use {
  crate::{
    std::{errno, stdio, stdlib::alloc},
    support::sync::Lock,
    types::{mbstate_t, off_t}
  },
  allocation::sync::Arc,
  allocator_api2::{boxed::Box, vec::Vec},
  core::{mem, ptr, slice}
};

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub(crate) enum SeekWhence {
  Start,
  Current,
  End
}

pub(crate) trait FileInner {
  fn read_impl(
    &mut self,
    buf: &mut [u8]
  ) -> Result<usize, i32>;
  fn write_impl(
    &mut self,
    buf: &[u8]
  ) -> Result<usize, i32>;
  fn seek_impl(
    &mut self,
    offset: off_t,
    whence: SeekWhence
  ) -> Result<off_t, i32>;
  fn close_impl(&mut self) -> Result<(), i32>;

  #[inline]
  fn get_fd(&self) -> Result<i32, i32> {
    Err(errno::EBADF)
  }
}

const MODE_READ: u8 = 1 << 1;
const MODE_WRITE: u8 = 1 << 2;
const MODE_MODIFY: u8 = 1 << 3;
const MODE_APPEND: u8 = 1 << 4;
const MODE_EXCLUSIVE: u8 = 1 << 5;
const MODE_CLOEXEC: u8 = 1 << 6;

#[repr(transparent)]
pub struct FileFlags {
  mode: u8
}

impl FileFlags {
  #[inline]
  pub fn from_bytes(bytes: &[u8]) -> Result<Self, i32> {
    let mut mode = 0u8;

    if bytes.is_empty() {
      return Err(errno::EINVAL);
    }

    if !(bytes[0] == b'a' || bytes[0] == b'r' || bytes[0] == b'w') {
      return Err(errno::EINVAL);
    }

    let mut errs = 0usize;
    let mut main_count = 0usize;
    let mut idx = 0usize;

    while let Some(ch) = bytes.get(idx).copied() {
      if ch == b'b' {
        idx += 1;
        continue;
      }

      match ch {
        | b'a' => {
          main_count += 1;
          mode |= MODE_APPEND;
        },
        | b'r' => {
          main_count += 1;
          mode |= MODE_READ;
        },
        | b'w' => {
          main_count += 1;
          mode |= MODE_WRITE;
        },
        | b'+' => {
          mode |= MODE_MODIFY;
        },
        | b'x' => {
          mode |= MODE_EXCLUSIVE;
        },
        | b'e' => {
          mode |= MODE_CLOEXEC;
        },
        | _ => errs += 1
      };

      idx += 1;
    }

    if errs != 0 || main_count != 1 {
      return Err(errno::EINVAL);
    }

    Ok(Self { mode })
  }

  #[inline]
  pub fn is_append(&self) -> bool {
    self.mode & MODE_APPEND != 0
  }

  #[inline]
  pub fn is_read(&self) -> bool {
    self.mode & MODE_READ != 0
  }

  #[inline]
  pub fn is_write(&self) -> bool {
    self.mode & MODE_WRITE != 0
  }

  #[inline]
  pub fn is_exclusive(&self) -> bool {
    self.mode & MODE_EXCLUSIVE != 0
  }

  #[inline]
  pub fn is_cloexec(&self) -> bool {
    self.mode & MODE_CLOEXEC != 0
  }

  #[inline]
  pub fn is_modifiable(&self) -> bool {
    self.mode & MODE_MODIFY != 0
  }

  #[inline]
  pub fn can_read(&self) -> bool {
    self.mode & (MODE_READ | MODE_MODIFY) != 0
  }

  #[inline]
  pub fn can_write(&self) -> bool {
    self.mode & (MODE_WRITE | MODE_APPEND | MODE_MODIFY) != 0
  }

  #[inline]
  pub fn is_ok(&self) -> bool {
    self.mode != 0
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum FileOp {
  Read,
  Write
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum FileOrientation {
  Narrow,
  Wide
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum BufferMode {
  Full,
  Line,
  None
}

impl BufferMode {
  #[inline]
  pub fn from_raw(bufmode: i32) -> Result<Self, i32> {
    match bufmode {
      | stdio::constants::_IOFBF => Ok(Self::Full),
      | stdio::constants::_IOLBF => Ok(Self::Line),
      | stdio::constants::_IONBF => Ok(Self::None),
      | _ => Err(errno::EINVAL)
    }
  }
}

#[derive(Debug)]
enum Buffer {
  Borrowed(*mut u8, usize),
  Owned(*mut u8, usize)
}

#[repr(C)]
pub(crate) struct FileHandle {
  inner: Box<dyn FileInner>,
  bufmode: BufferMode,
  buf: Buffer,
  buflen: usize,
  bufpos: usize,  // main buffer cursor
  buffill: usize, // valid bytes in main buffer
  ungetc: Vec<u8>,
  ungetcpos: usize, // ungetc buffer cursor
  ps: mbstate_t,
  flags: FileFlags,
  orientation: Option<FileOrientation>,
  prev_op: Option<FileOp>,
  err: bool,
  eof: bool,
  locks: Arc<Lock<usize>>
}

impl FileHandle {
  #[inline]
  pub fn new(
    inner: Box<dyn FileInner>,
    buflen: usize,
    bufmode: i32,
    mode: &[u8]
  ) -> Result<Self, i32> {
    let flags = FileFlags::from_bytes(mode)?;
    let bufmode = BufferMode::from_raw(bufmode)?;

    let ptr: *mut u8 = alloc::rs_calloc(buflen, 1).cast();
    if ptr.is_null() {
      return Err(errno::ENOMEM);
    }

    let buf = Buffer::Owned(ptr, buflen);

    Ok(Self {
      inner,
      bufmode,
      buf,
      buflen,
      bufpos: 0,
      buffill: 0,
      ungetc: Vec::new(),
      ungetcpos: 0,
      ps: mbstate_t::new(),
      flags,
      orientation: None,
      prev_op: None,
      err: false,
      eof: false,
      locks: Arc::new(Lock::new(0))
    })
  }

  #[inline]
  pub fn readable(&self) -> bool {
    self.flags.can_read()
  }

  #[inline]
  pub fn writeable(&self) -> bool {
    self.flags.can_write()
  }

  #[inline]
  pub fn reading(&self) -> bool {
    if (self.readable() && !self.writeable()) ||
      self.prev_op == Some(FileOp::Read)
    {
      return true;
    }

    false
  }

  #[inline]
  pub fn writing(&self) -> bool {
    if (!self.readable() && self.writeable()) ||
      self.prev_op == Some(FileOp::Write)
    {
      return true;
    }

    false
  }

  #[inline]
  pub fn fileno(&self) -> Result<i32, i32> {
    self.inner.get_fd()
  }

  #[inline]
  pub fn trylock(&self) -> bool {
    match self.locks.try_lock() {
      | Some(mut count) => {
        *count += 1;
        mem::forget(count);
        true
      },
      | None => false
    }
  }

  #[inline]
  pub fn lock(&self) {
    let mut count = self.locks.lock();
    *count += 1;
    mem::forget(count);
  }

  #[inline]
  pub fn unlock(&self) {
    unsafe {
      *self.locks.data_ptr() -= 1;
      self.locks.force_unlock(lock_api::GuardSend::default());
    }
  }

  #[inline]
  pub fn eof(&self) -> i32 {
    self.eof as i32
  }

  #[inline]
  pub fn error(&self) -> i32 {
    self.err as i32
  }

  #[inline]
  pub fn clearerr(&mut self) {
    self.eof = false;
    self.err = false;
  }

  #[inline]
  pub fn wide(
    &mut self,
    mode: i32
  ) -> i32 {
    if mode != 0 && self.orientation.is_none() {
      if mode > 0 {
        self.orientation = Some(FileOrientation::Wide);
      } else {
        self.orientation = Some(FileOrientation::Narrow);
      }
    }

    if self.orientation == Some(FileOrientation::Wide) {
      1
    } else if self.orientation == Some(FileOrientation::Narrow) {
      -1
    } else {
      0
    }
  }

  #[inline]
  pub fn flush(&mut self) -> Result<(), i32> {
    if self.reading() {
      let count = self.buffill.saturating_sub(self.bufpos) +
        self.ungetc.len().saturating_sub(self.ungetcpos);

      if count != 0 {
        match self.inner.seek_impl(-(count as off_t), SeekWhence::Current) {
          | Ok(_) => {},
          | Err(e) if e == errno::ESPIPE => return Ok(()),
          | Err(e) => {
            self.err = true;
            return Err(e);
          }
        }
      }

      self.bufpos = 0;
      self.buffill = 0;
      self.prev_op = None;
      self.ps.reset();
      self.ungetc.clear();
      self.ungetcpos = 0;

      return Ok(());
    }

    if !self.writeable() {
      self.err = true;
      return Err(errno::EBADF);
    }

    let base = match self.buf {
      | Buffer::Borrowed(s, l) => unsafe { slice::from_raw_parts(s, l) },
      | Buffer::Owned(s, l) => unsafe { slice::from_raw_parts(s, l) }
    };

    let mut written = 0usize;
    while written < self.bufpos {
      let pending = &base[written..self.bufpos];

      let amount = match self.inner.write_impl(pending) {
        | Ok(a) => a,
        | Err(e) => {
          self.err = true;
          return Err(e);
        }
      };

      if amount == 0 {
        self.err = true;
        return Err(errno::EIO);
      }

      written += amount;
    }

    self.bufpos = 0;
    self.prev_op = None;
    self.ps.reset();

    Ok(())
  }

  #[inline]
  pub fn close(&mut self) -> Result<(), i32> {
    let flush_res = self.flush();
    let close_res = self.inner.close_impl();

    if let Buffer::Owned(p, sz) = &self.buf {
      alloc::rs_free_sized((*p).cast(), *sz);
    }

    flush_res.and(close_res)
  }

  #[inline]
  pub fn setvbuf(
    &mut self,
    buf: *mut u8,
    size: usize,
    ty: i32
  ) -> Result<(), i32> {
    let ty = BufferMode::from_raw(ty)?;

    if !buf.is_null() && size == 0 {
      return Err(errno::EINVAL);
    }

    if buf.is_null() && size == 0 && ty != BufferMode::None {
      self.bufmode = ty;
      return Ok(());
    }

    if buf.is_null() && size != 0 && ty != BufferMode::None {
      if let Buffer::Owned(p, _) = &self.buf {
        let p: *mut u8 = alloc::rs_realloc((*p).cast(), size).cast();
        if p.is_null() {
          return Err(errno::ENOMEM);
        }

        self.buf = Buffer::Owned(p, size);
        self.buflen = size;
      } else {
        let p: *mut u8 = alloc::rs_calloc(size, 1).cast();
        if p.is_null() {
          return Err(errno::ENOMEM);
        }

        self.buf = Buffer::Owned(p, size);
        self.buflen = size;
      }
    } else {
      if let Buffer::Owned(p, sz) = &self.buf {
        alloc::rs_free_sized((*p).cast(), *sz);
      }

      if ty == BufferMode::None {
        self.buf = Buffer::Borrowed(ptr::NonNull::<u8>::dangling().as_ptr(), 0);
        self.buflen = 0;
      } else {
        self.buf = Buffer::Borrowed(buf, size);
        self.buflen = size;
      }
    }

    self.bufmode = ty;

    Ok(())
  }
}
