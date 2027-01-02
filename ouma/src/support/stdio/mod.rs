use {
  crate::{
    std::{
      errno,
      stdio::{self, fpos_t},
      stdlib,
      wchar
    },
    support::locale,
    types::{mbstate_t, off_t}
  },
  allocation::boxed::Box,
  core::{
    ffi::CStr,
    ptr,
    slice,
    sync::atomic::{AtomicBool, Ordering}
  }
};

pub mod fdio;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub(crate) enum SeekWhence {
  Start,
  Current,
  End
}

impl SeekWhence {
  #[inline]
  pub fn into_raw(&self) -> i32 {
    match self {
      | SeekWhence::Current => stdio::constants::SEEK_CUR,
      | SeekWhence::End => stdio::constants::SEEK_END,
      | SeekWhence::Start => stdio::constants::SEEK_SET
    }
  }

  #[inline]
  pub fn from_raw(whence: i32) -> Result<Self, i32> {
    match whence {
      | stdio::constants::SEEK_CUR => Ok(Self::Current),
      | stdio::constants::SEEK_END => Ok(Self::End),
      | stdio::constants::SEEK_SET => Ok(Self::Start),
      | _ => Err(errno::EBADF)
    }
  }
}

pub(crate) trait FileInner: 'static + Sync {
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

  #[inline]
  fn get_pid(&self) -> Result<i32, i32> {
    Err(errno::EBADF)
  }

  #[inline]
  fn is_pipe(&self) -> bool {
    false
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

    match bytes[0] {
      | b'a' => mode |= MODE_APPEND,
      | b'r' => mode |= MODE_READ,
      | b'w' => mode |= MODE_WRITE,
      | _ => return Err(errno::EINVAL)
    };

    let mut idx = 1usize;

    while let Some(ch) = bytes.get(idx).copied() {
      match ch {
        | b'+' => mode |= MODE_MODIFY,
        | b'e' => mode |= MODE_CLOEXEC,
        | b'x' => mode |= MODE_EXCLUSIVE,
        | b'b' => {},
        | _ => return Err(errno::EINVAL)
      };

      idx += 1;
    }

    Ok(Self { mode })
  }

  #[inline]
  pub const fn read() -> Self {
    Self { mode: MODE_READ | MODE_MODIFY }
  }

  #[inline]
  pub const fn read_only() -> Self {
    Self { mode: MODE_READ }
  }

  #[inline]
  pub const fn write() -> Self {
    Self { mode: MODE_WRITE | MODE_MODIFY }
  }

  #[inline]
  pub const fn write_only() -> Self {
    Self { mode: MODE_WRITE }
  }

  #[inline]
  pub const fn append() -> Self {
    Self { mode: MODE_APPEND | MODE_MODIFY }
  }

  #[inline]
  pub const fn append_only() -> Self {
    Self { mode: MODE_APPEND }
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

impl Buffer {
  #[inline]
  pub fn capacity(&self) -> usize {
    match self {
      | Self::Borrowed(_, sz) => *sz,
      | Self::Owned(_, sz) => *sz
    }
  }

  #[inline]
  pub fn as_slice(&self) -> &[u8] {
    match self {
      | Self::Borrowed(p, sz) => unsafe { slice::from_raw_parts(*p, *sz) },
      | Self::Owned(p, sz) => unsafe { slice::from_raw_parts(*p, *sz) }
    }
  }

  #[inline]
  pub fn as_mut_slice(&mut self) -> &mut [u8] {
    match self {
      | Self::Borrowed(p, sz) => unsafe { slice::from_raw_parts_mut(*p, *sz) },
      | Self::Owned(p, sz) => unsafe { slice::from_raw_parts_mut(*p, *sz) }
    }
  }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum IOError {
  EndOfFile,
  Errno(i32),
  Partial(usize, Option<i32>)
}

impl IOError {
  #[inline]
  pub fn get_errno(self) -> Option<i32> {
    match self {
      | Self::Errno(e) => Some(e),
      | Self::Partial(_, e) => e,
      | Self::EndOfFile => None
    }
  }
}

enum InnerOwnership {
  Global(&'static mut dyn FileInner),
  Owned(Box<dyn FileInner>)
}

impl InnerOwnership {
  #[inline]
  fn read_impl(
    &mut self,
    buf: &mut [u8]
  ) -> Result<usize, i32> {
    match self {
      | Self::Global(g) => g.read_impl(buf),
      | Self::Owned(o) => o.read_impl(buf)
    }
  }

  #[inline]
  fn write_impl(
    &mut self,
    buf: &[u8]
  ) -> Result<usize, i32> {
    match self {
      | Self::Global(g) => g.write_impl(buf),
      | Self::Owned(o) => o.write_impl(buf)
    }
  }

  #[inline]
  fn seek_impl(
    &mut self,
    offset: off_t,
    whence: SeekWhence
  ) -> Result<off_t, i32> {
    {
      match self {
        | Self::Global(g) => g.seek_impl(offset, whence),
        | Self::Owned(o) => o.seek_impl(offset, whence)
      }
    }
  }

  #[inline]
  fn close_impl(&mut self) -> Result<(), i32> {
    {
      match self {
        | Self::Global(g) => g.close_impl(),
        | Self::Owned(o) => o.close_impl()
      }
    }
  }

  #[inline]
  fn get_fd(&self) -> Result<i32, i32> {
    match self {
      | Self::Global(g) => g.get_fd(),
      | Self::Owned(o) => o.get_fd()
    }
  }

  #[inline]
  fn get_pid(&self) -> Result<i32, i32> {
    match self {
      | Self::Global(g) => g.get_pid(),
      | Self::Owned(o) => o.get_pid()
    }
  }

  #[inline]
  fn is_pipe(&self) -> bool {
    match self {
      | Self::Global(g) => g.is_pipe(),
      | Self::Owned(o) => o.is_pipe()
    }
  }
}

#[repr(C)]
pub(crate) struct FileHandle {
  inner: InnerOwnership,
  initial: [u8; 1],
  ungetbuf: [u8; stdlib::constants::MB_LEN_MAX],
  ungetclen: usize,
  buf: Buffer,
  bufpos: usize,     // current position in (some) buffer
  bufread: usize, // number of bytes that have been read by a reading function
  bufwritten: usize, // number of bytes that have been writtten by a writing function
  bufmode: BufferMode,
  ps: mbstate_t,
  flags: FileFlags,
  orientation: Option<FileOrientation>,
  prev_op: Option<FileOp>,
  err: bool,
  eof: bool,
  is_closed: AtomicBool
}

// C wrappers are backed by FileHandle's Reentrant Mutex
// if you use *_unlocked routines on global streams such as stdout
// I feel so sorry for you :^)
unsafe impl Sync for FileHandle {}

impl FileHandle {
  #[inline]
  pub fn new(
    inner: Box<dyn FileInner>,
    optbuf: Option<*mut u8>, // some functions like fmemopen might provide their own buffer from the start
    buflen: usize,
    bufmode: BufferMode,
    flags: FileFlags
  ) -> Result<Self, i32> {
    let buf = match bufmode {
      | BufferMode::None => Buffer::Borrowed(ptr::dangling_mut(), 0),
      | _ => {
        if let Some(b) = optbuf {
          Buffer::Borrowed(b, buflen)
        } else {
          let ptr: *mut u8 = stdlib::alloc::rs_calloc(buflen, 1).cast();
          if ptr.is_null() {
            return Err(errno::ENOMEM);
          }
          Buffer::Owned(ptr, buflen)
        }
      }
    };

    let inner = InnerOwnership::Owned(inner);

    Ok(Self {
      inner,
      initial: [0],
      ungetbuf: [0; stdlib::constants::MB_LEN_MAX],
      ungetclen: 0,
      buf,
      bufpos: 0,
      bufread: 0,
      bufwritten: if matches!(bufmode, BufferMode::None) { 0 } else { buflen },
      bufmode,
      ps: mbstate_t::new(),
      flags,
      orientation: None,
      prev_op: None,
      err: false,
      eof: false,
      is_closed: AtomicBool::new(false)
    })
  }

  #[inline]
  pub const fn fd(
    inner: &'static mut dyn FileInner,
    buf: *mut u8,
    buflen: usize,
    bufmode: BufferMode,
    flags: FileFlags
  ) -> Self {
    let buf = match bufmode {
      | BufferMode::None => Buffer::Borrowed(ptr::dangling_mut(), 0),
      | _ => Buffer::Borrowed(buf, buflen)
    };

    let inner = InnerOwnership::Global(inner);

    Self {
      inner,
      initial: [0],
      ungetbuf: [0; stdlib::constants::MB_LEN_MAX],
      ungetclen: 0,
      buf,
      bufpos: 0,
      bufread: 0,
      bufwritten: if matches!(bufmode, BufferMode::None) { 0 } else { buflen },
      bufmode,
      ps: mbstate_t::new(),
      flags,
      orientation: None,
      prev_op: None,
      err: false,
      eof: false,
      is_closed: AtomicBool::new(false)
    }
  }

  #[inline]
  pub unsafe fn from_raw<'a>(ptr: *mut Self) -> Result<&'a mut Self, i32> {
    if ptr.is_null() {
      return Err(errno::EBADF);
    }
    let is_closed = unsafe { (&*ptr).is_closed.load(Ordering::Relaxed) };
    if is_closed {
      return Err(errno::EBADF);
    }
    Ok(unsafe { &mut *ptr })
  }

  #[inline]
  pub unsafe fn from_raw_boxed<'a>(ptr: *mut Self) -> Result<Box<Self>, i32> {
    if ptr.is_null() {
      return Err(errno::EBADF);
    }
    let is_closed = unsafe { (&*ptr).is_closed.load(Ordering::Relaxed) };
    if is_closed {
      return Err(errno::EBADF);
    }
    Ok(unsafe { Box::from_raw(ptr) })
  }

  #[inline]
  pub fn into_raw_boxed(self) -> Result<*mut Self, i32> {
    let b = Box::try_new(self).map_err(|_| errno::ENOMEM)?;
    Ok(Box::into_raw(b))
  }

  #[inline]
  pub(crate) fn is_pipe(&self) -> bool {
    self.inner.is_pipe()
  }

  #[inline]
  pub(crate) fn pid(&self) -> Result<i32, i32> {
    self.inner.get_pid()
  }

  #[inline]
  pub(crate) fn readable(&self) -> bool {
    self.flags.can_read()
  }

  #[inline]
  pub(crate) fn writeable(&self) -> bool {
    self.flags.can_write()
  }

  #[inline]
  pub(crate) fn reading(&self) -> bool {
    if (self.readable() && !self.writeable()) ||
      self.prev_op == Some(FileOp::Read)
    {
      return true;
    }

    false
  }

  #[inline]
  pub(crate) fn writing(&self) -> bool {
    if (!self.readable() && self.writeable()) ||
      self.prev_op == Some(FileOp::Write)
    {
      return true;
    }

    false
  }

  #[inline]
  pub(crate) fn set_err(&mut self) {
    self.err = true;
  }

  #[inline]
  pub(crate) fn is_unoriented(&self) -> bool {
    self.orientation.is_none()
  }

  #[inline]
  pub(crate) fn is_narrow_oriented(&self) -> bool {
    matches!(self.orientation, Some(FileOrientation::Narrow))
  }

  #[inline]
  pub(crate) fn is_wide_oriented(&self) -> bool {
    matches!(self.orientation, Some(FileOrientation::Wide))
  }

  #[inline]
  pub(crate) fn set_closed(&self) {
    self.is_closed.store(true, Ordering::Relaxed);
  }

  #[inline]
  pub fn trylock(&self) -> bool {
    // TODO: ReentrantMutex
    true
  }

  #[inline]
  pub fn lock(&self) {
    // TODO: ReentrantMutex
  }

  #[inline]
  pub fn unlock(&self) {
    // TODO: ReentrantMutex
  }

  #[inline]
  pub fn fileno(&self) -> Result<i32, i32> {
    self.inner.get_fd()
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
      let count = self.bufread as off_t;

      if count != 0 {
        if let Err(e) = self.inner.seek_impl(-count, SeekWhence::Current) {
          if e != errno::ESPIPE {
            self.err = true;
            return Err(e);
          }
        }
      }

      self.ungetclen = 0;
      self.bufpos = 0;
      self.bufread = 0;
      self.prev_op = None;
      self.ps.reset();

      return Ok(());
    }

    if !self.writeable() {
      self.err = true;
      return Err(errno::EBADF);
    }

    let mut remaining = self.bufpos;

    self.bufpos = 0;
    self.bufwritten =
      if self.bufmode == BufferMode::Full || self.bufmode == BufferMode::Line {
        self.buf.capacity()
      } else {
        0
      };

    let mut offset = 0usize;
    while remaining != 0 {
      let base = self.buf.as_slice();
      let result =
        match self.inner.write_impl(&base[offset..offset + remaining]) {
          | Ok(t) if t != 0 => Ok(t),
          | Ok(_) => Err(errno::EIO),
          | Err(e) => Err(e)
        };

      match result {
        | Ok(t) => {
          remaining -= t;
          offset += t;
        },
        | Err(e) => {
          if offset > 0 {
            let buf = self.buf.as_mut_slice();
            buf.copy_within(offset..offset + remaining, 0);
          }

          self.bufpos = remaining;

          self.bufwritten -= remaining;

          self.err = true;

          return Err(e);
        }
      }
    }

    self.prev_op = None;
    self.ps.reset();

    Ok(())
  }

  #[inline]
  pub fn close(&mut self) -> Result<(), i32> {
    let flush_res = self.flush();
    let close_res = self.inner.close_impl();

    if let Buffer::Owned(p, sz) = &self.buf {
      stdlib::alloc::rs_free_sized((*p).cast(), *sz);
    }

    flush_res.and(close_res)
  }

  #[inline]
  pub fn setvbuf(
    &mut self,
    buf: *mut u8,
    size: usize,
    mode: i32
  ) -> Result<(), i32> {
    let mode = BufferMode::from_raw(mode)?;

    if mode == BufferMode::None {
      if let Buffer::Owned(p, sz) = &self.buf {
        stdlib::alloc::rs_free_sized((*p).cast(), *sz);
      }

      self.buf = Buffer::Borrowed(ptr::dangling_mut(), 0);
    } else {
      let size = if buf.is_null() && size == 0 {
        stdio::constants::BUFSIZ
      } else if size == 0 {
        return Err(errno::EINVAL);
      } else {
        size
      };

      if buf.is_null() {
        if let Buffer::Owned(p, _) = &self.buf {
          let p: *mut u8 = stdlib::alloc::rs_realloc((*p).cast(), size).cast();
          if p.is_null() {
            return Err(errno::ENOMEM);
          }

          self.buf = Buffer::Owned(p, size);
        } else {
          let p: *mut u8 = stdlib::alloc::rs_calloc(size, 1).cast();
          if p.is_null() {
            return Err(errno::ENOMEM);
          }

          self.buf = Buffer::Owned(p, size);
        }
      } else {
        if let Buffer::Owned(p, sz) = &self.buf {
          stdlib::alloc::rs_free_sized((*p).cast(), *sz);
        }

        self.buf = Buffer::Borrowed(buf, size);
      }
    }

    self.ungetclen = 0;
    self.bufmode = mode;
    self.bufpos = 0;
    self.bufread = 0;
    self.bufwritten =
      if self.bufmode == BufferMode::Full || self.bufmode == BufferMode::Line {
        self.buf.capacity()
      } else {
        0
      };

    Ok(())
  }

  #[inline]
  pub fn seek(
    &mut self,
    offset: off_t,
    whence: SeekWhence
  ) -> Result<(), i32> {
    self.flush()?;

    self.inner.seek_impl(offset, whence)?;

    self.ungetclen = 0;
    self.bufpos = 0;
    self.bufread = 0;
    self.bufwritten =
      if self.bufmode == BufferMode::Full || self.bufmode == BufferMode::Line {
        self.buf.capacity()
      } else {
        0
      };
    self.eof = false;
    self.prev_op = None;

    if self.orientation == Some(FileOrientation::Wide) ||
      self.orientation.is_none()
    {
      self.ps.reset();
    }

    Ok(())
  }

  #[inline]
  pub fn tell(&mut self) -> Result<off_t, i32> {
    let whence = if self.flags.is_append() &&
      self.prev_op == Some(FileOp::Write) &&
      self.bufpos > 0
    {
      SeekWhence::End
    } else {
      SeekWhence::Current
    };

    let mut offset = self.inner.seek_impl(0, whence)?;

    if let Some(op) = self.prev_op {
      match op {
        | FileOp::Read => offset -= self.bufread as off_t,
        | FileOp::Write => {
          let n = self.bufpos as off_t;
          if n > 0 {
            if offset > off_t::MAX - n {
              return Err(errno::EOVERFLOW);
            }
            offset += n;
          }
        }
      };
    }

    if offset < 0 {
      return Err(errno::ESPIPE);
    }

    Ok(offset)
  }

  #[inline]
  pub fn setpos(
    &mut self,
    pos: &fpos_t
  ) -> Result<(), i32> {
    // on success it clears eof flag
    self.seek(pos.offset, SeekWhence::Start)?;

    Ok(())
  }

  #[inline]
  pub fn getpos(
    &mut self,
    pos: &mut fpos_t
  ) -> Result<(), i32> {
    let offset = self.tell()?;

    pos.offset = offset;

    Ok(())
  }

  #[inline]
  pub fn rewind(&mut self) {
    let _ = self.seek(0, SeekWhence::Start);
    self.err = false;
  }

  #[inline]
  fn refill(&mut self) -> Result<(), IOError> {
    self.bufread = 0;
    self.bufpos = 0;

    if self.eof {
      return Err(IOError::EndOfFile);
    }

    if self.bufmode == BufferMode::None {
      self.buf = Buffer::Borrowed(self.initial.as_mut_ptr(), 1);
    }

    let buffer = self.buf.as_mut_slice();

    match self.inner.read_impl(buffer) {
      | Ok(r) => {
        if r > 0 {
          self.bufread = r;
          return Ok(());
        }
        self.eof = true;
        Err(IOError::EndOfFile)
      },
      | Err(e) => {
        self.err = true;
        Err(IOError::Errno(e))
      }
    }
  }

  #[inline]
  fn purge_unget_chars(
    &mut self,
    n: usize
  ) {
    debug_assert!(n <= self.ungetclen);

    self.ungetbuf.copy_within(n..self.ungetclen, 0);
    self.ungetclen -= n;
  }

  #[inline]
  fn consume_from_unget(
    &mut self,
    dst: &mut [u8]
  ) -> usize {
    let n = dst.len().min(self.ungetclen);

    dst[..n].copy_from_slice(&self.ungetbuf[..n]);

    self.purge_unget_chars(n);

    n
  }

  #[inline]
  pub fn read(
    &mut self,
    buffer: *mut u8,
    size: usize,
    count: usize
  ) -> Result<usize, IOError> {
    let Some(total) = size.checked_mul(count) else {
      self.err = true;
      return Err(IOError::Errno(errno::EOVERFLOW));
    };

    if total == 0 {
      return Ok(0);
    }

    if buffer.is_null() {
      return Err(IOError::Errno(errno::EINVAL));
    }

    if self.eof {
      return Err(IOError::EndOfFile);
    }

    if !self.readable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    if self.orientation == Some(FileOrientation::Wide) {
      self.err = true;
      return Err(IOError::Errno(errno::EINVAL));
    }

    self.wide(-1);

    self.prev_op = Some(FileOp::Read);

    let mut out = unsafe { slice::from_raw_parts_mut(buffer, total) };
    let mut resid = out.len();

    if self.ungetclen > 0 {
      let n = self.consume_from_unget(&mut out[..resid]);

      resid -= n;
      out = &mut out[n..];
    }

    if self.bufmode == BufferMode::None &&
      !buffer.is_null() &&
      self.bufread == 0
    {
      let mut result = count;

      self.bufpos = 0;
      self.bufread = 0;

      while resid != 0 {
        let r = self.inner.read_impl(out);
        let r = match r {
          | Err(e) => {
            self.err = true;
            return Err(IOError::Partial((total - resid) / size, Some(e)));
          },
          | Ok(0) => {
            self.eof = true;
            result = (total - resid) / size;
            break;
          },
          | Ok(r) => r
        };

        out = &mut out[r..];
        resid -= r;
      }

      return Ok(result);
    }

    while resid > self.bufread {
      let r = self.bufread;

      let src = self.buf.as_slice();
      out[..r].copy_from_slice(&src[self.bufpos..self.bufpos + r]);

      resid -= r;
      self.bufpos += r;
      out = &mut out[r..];

      match self.refill() {
        | Err(IOError::EndOfFile) => {
          return Err(IOError::Partial((total - resid) / size, None));
        },
        | Err(IOError::Errno(e)) => {
          return Err(IOError::Partial((total - resid) / size, Some(e)));
        },
        | _ => {}
      }
    }

    let src = self.buf.as_slice();
    out[..resid].copy_from_slice(&src[self.bufpos..self.bufpos + resid]);

    self.bufpos += resid;
    self.bufread -= resid;

    Ok(count)
  }

  #[inline]
  pub fn getc(&mut self) -> Result<u8, IOError> {
    if !self.readable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(-1);

    self.prev_op = Some(FileOp::Read);

    if self.ungetclen > 0 {
      let mut b = [0u8; 1];

      self.consume_from_unget(&mut b);

      return Ok(b[0]);
    }

    if self.bufread == 0 {
      self.refill()?;
    }

    let buf = self.buf.as_slice();
    let b = buf[self.bufpos];

    self.bufpos += 1;
    self.bufread -= 1;

    Ok(b)
  }

  #[inline]
  pub fn gets(
    &mut self,
    buf: *mut u8,
    n: i32
  ) -> Result<*mut u8, IOError> {
    if n <= 0 {
      return Err(IOError::Errno(errno::EINVAL));
    }

    if !self.readable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(-1);

    self.prev_op = Some(FileOp::Read);

    let sz = n as usize;

    let mut s = unsafe { slice::from_raw_parts_mut(buf, sz) };
    let mut n = sz - 1;

    while self.ungetclen > 0 && n != 0 {
      let available = self.ungetclen.min(n);

      let newline = self.ungetbuf[..available].iter().position(|&c| c == b'\n');

      let len = newline.map_or(available, |pos| pos + 1);

      self.consume_from_unget(&mut s[..len]);

      s = &mut s[len..];
      n -= len;

      if newline.is_some() {
        s[0] = b'\0';
        return Ok(buf);
      }
    }

    while n != 0 {
      if self.bufread == 0 {
        match self.refill() {
          | Ok(()) => {},
          | Err(e) => {
            if s.len() == sz {
              return Err(e);
            }
            break;
          }
        }
      }

      let len = self.bufread.min(n);

      let src = self.buf.as_slice();
      if let Some(t) = &src[self.bufpos..self.bufpos + len]
        .iter()
        .copied()
        .position(|c| c == b'\n')
      {
        let len = t + 1;

        s[..len].copy_from_slice(&src[self.bufpos..self.bufpos + len]);

        self.bufread -= len;
        self.bufpos += len;

        s[len] = b'\0';
        return Ok(buf);
      }

      s[..len].copy_from_slice(&src[self.bufpos..self.bufpos + len]);

      self.bufread -= len;
      self.bufpos += len;

      s = &mut s[len..];
      n -= len;
    }

    s[0] = b'\0';

    Ok(buf)
  }

  #[inline]
  pub fn ungetc(
    &mut self,
    c: i32
  ) -> Result<u8, IOError> {
    if c == stdio::constants::EOF || self.writing() || self.ungetclen != 0 {
      return Err(IOError::EndOfFile);
    }

    let c = c as u8;

    self.ungetbuf[0] = c;
    self.ungetclen = 1;

    self.eof = false;

    Ok(c)
  }

  #[inline]
  pub fn getwc(&mut self) -> Result<u32, IOError> {
    if !self.readable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(1);

    self.prev_op = Some(FileOp::Read);

    if self.bufread == 0 && self.ungetclen == 0 {
      self.refill()?;
    }

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let mut wc = 0u32;

    loop {
      let buffer = self.buf.as_slice();

      let need_purge_unget = self.ungetclen > 0;
      let input = if need_purge_unget {
        &self.ungetbuf[..self.ungetclen]
      } else {
        &buffer[self.bufpos..self.bufpos + self.bufread]
      };

      let conv = (ctype.converter.mbtoc32)(&mut wc, input, &mut self.ps);

      if conv == -1 {
        self.err = true;
        return Err(IOError::Errno(errno::EILSEQ));
      } else if conv == -2 {
        match self.refill() {
          | Ok(()) => continue,
          | Err(IOError::EndOfFile) => {
            self.err = true;
            return Err(IOError::Errno(errno::EILSEQ));
          },
          | Err(e) => return Err(e)
        };
      } else if conv == 0 {
        if need_purge_unget {
          self.purge_unget_chars(1);
        } else {
          self.bufpos += 1;
          self.bufread -= 1;
        }
        return Ok(0);
      } else {
        let conv = conv as usize;
        if need_purge_unget {
          self.purge_unget_chars(conv);
        } else {
          self.bufpos += conv;
          self.bufread -= conv;
        }
        return Ok(wc);
      }
    }
  }

  #[inline]
  pub fn getws(
    &mut self,
    buf: *mut u32,
    n: i32
  ) -> Result<*mut u32, IOError> {
    if n <= 0 {
      return Err(IOError::Errno(errno::EINVAL));
    }

    if !self.readable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(1);

    self.prev_op = Some(FileOp::Read);

    let sz = n as usize;

    let s = unsafe { slice::from_raw_parts_mut(buf, sz) };
    let mut n = sz - 1;
    let mut k = 0usize;

    while n != 0 {
      let wc = match self.getwc() {
        | Ok(wc) => wc,
        | Err(e) => {
          if k == 0 {
            return Err(e);
          }
          break;
        }
      };

      s[k] = wc;
      k += 1;

      if wc == '\n'.into() {
        break;
      }

      n -= 1;
    }

    s[k] = 0;

    Ok(buf)
  }

  #[inline]
  pub fn ungetwc(
    &mut self,
    wc: u32
  ) -> Result<u32, IOError> {
    if wc == wchar::constants::WEOF || self.writing() || self.ungetclen != 0 {
      return Err(IOError::EndOfFile);
    }

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];

    let result = (ctype.converter.c32tomb)(&mut buffer, wc);
    if result <= 0 {
      self.err = true;
      return Err(IOError::EndOfFile);
    }

    let len = result as usize;

    if len > self.ungetbuf.len() {
      return Err(IOError::EndOfFile);
    }

    self.ungetbuf[..len].copy_from_slice(&buffer[..len]);
    self.ungetclen = len;

    self.eof = false;

    Ok(wc)
  }

  #[inline]
  fn copy_from_write(
    &mut self,
    buf: &[u8]
  ) {
    debug_assert!(buf.len() <= self.bufwritten);
    debug_assert!(self.bufpos + self.bufwritten == self.buf.capacity());

    let pos = self.bufpos;
    let target = self.buf.as_mut_slice();
    target[pos..pos + buf.len()].copy_from_slice(buf);
  }

  #[inline]
  pub fn write(
    &mut self,
    buffer: *const u8,
    size: usize,
    count: usize
  ) -> Result<usize, IOError> {
    let Some(total) = size.checked_mul(count) else {
      self.err = true;
      return Err(IOError::Errno(errno::EOVERFLOW));
    };

    if total == 0 {
      return Ok(0);
    }

    if buffer.is_null() {
      return Err(IOError::Errno(errno::EINVAL));
    }

    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    if self.prev_op != Some(FileOp::Write) {
      if self.prev_op == Some(FileOp::Read) {
        self.err = false;
        self.bufpos = 0;
        self.bufpos = 0;
      }

      self.bufwritten =
        if matches!(self.bufmode, BufferMode::Full | BufferMode::Line) {
          self.buf.capacity()
        } else {
          0
        };
    }

    self.prev_op = Some(FileOp::Write);

    let mut buf = unsafe { slice::from_raw_parts(buffer, total) };
    let mut bytes = 0usize;
    let mut n = total;

    match self.bufmode {
      | BufferMode::Full => {
        while n != 0 {
          let mut written = self.bufwritten;

          if self.bufpos != 0 && n > written {
            self.copy_from_write(&buf[..written]);
            self.bufpos += written;

            if let Err(e) = self.flush() {
              return Err(IOError::Partial(bytes / size, Some(e)));
            }
          } else if n >= self.buf.capacity() {
            let result = self.inner.write_impl(&buf[..written]);
            match result {
              | Ok(w) if w > 0 => written = w,
              | Ok(_) => {
                self.err = true;
                return Err(IOError::Partial(bytes / size, Some(errno::EIO)));
              },
              | Err(e) => {
                self.err = true;
                return Err(IOError::Partial(bytes / size, Some(e)));
              }
            };
          } else {
            written = n;

            self.copy_from_write(&buf[..written]);

            self.bufwritten -= written;
            self.bufpos += written;
          }

          buf = &buf[written..];
          n -= written;
          bytes += written;
        }
      },
      | BufferMode::Line => {
        while n != 0 {
          let nlpos =
            if let Some(nl) = buf[..n].iter().position(|&ch| ch == b'\n') {
              nl + 1
            } else {
              n + 1
            };

          let s = nlpos.min(n);
          let mut written = self.bufwritten;

          if self.bufpos != 0 && s > written {
            self.copy_from_write(&buf[..written]);
            self.bufpos += written;

            if let Err(e) = self.flush() {
              return Err(IOError::Partial(bytes / size, Some(e)));
            }
          } else if s >= self.buf.capacity() {
            let result = self.inner.write_impl(&buf[..written]);
            match result {
              | Ok(w) if w > 0 => written = w,
              | Ok(_) => {
                self.err = true;
                return Err(IOError::Partial(bytes / size, Some(errno::EIO)));
              },
              | Err(e) => {
                self.err = true;
                return Err(IOError::Partial(bytes / size, Some(e)));
              }
            };
          } else {
            written = s;

            self.copy_from_write(&buf[..written]);

            self.bufwritten -= written;
            self.bufpos += written;
          }

          if written == nlpos {
            if let Err(e) = self.flush() {
              return Err(IOError::Partial(bytes / size, Some(e)));
            }
          }

          buf = &buf[written..];
          n -= written;
          bytes += written;
        }
      },
      | BufferMode::None => {
        while n != 0 {
          let result = self.inner.write_impl(&buf[..n]);
          let written = match result {
            | Ok(w) if w > 0 => w,
            | Ok(_) => {
              self.err = true;
              return Err(IOError::Partial(bytes / size, Some(errno::EIO)));
            },
            | Err(e) => {
              self.err = true;
              return Err(IOError::Partial(bytes / size, Some(e)));
            }
          };

          buf = &buf[written..];
          n -= written;
          bytes += written;
        }
      }
    };

    self.prev_op = Some(FileOp::Write);

    Ok(bytes / size)
  }

  #[inline]
  pub fn putc(
    &mut self,
    ch: u8
  ) -> Result<u8, IOError> {
    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(-1);

    let p: *const u8 = &ch;
    if let Err(e) = self.write(p, 1, 1) { Err(e) } else { Ok(ch) }
  }

  #[inline]
  pub fn puts(
    &mut self,
    s: &CStr
  ) -> Result<(), IOError> {
    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(-1);

    let bytes = s.to_bytes();

    self.write(bytes.as_ptr(), 1, bytes.len()).map(|_| ())
  }

  #[inline]
  pub(crate) fn puts_(
    &mut self,
    s: &CStr
  ) -> Result<(), IOError> {
    const NEWLINE: u8 = b'\n';

    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(-1);

    let bytes = s.to_bytes();

    self.write(bytes.as_ptr(), 1, bytes.len()).map(|_| ())?;
    self.write(&NEWLINE, 1, 1).map(|_| ())?;

    Ok(())
  }

  #[inline]
  pub fn putwc(
    &mut self,
    ch: u32
  ) -> Result<u32, IOError> {
    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(1);

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
    let len = (ctype.converter.c32tomb)(&mut buffer, ch);
    if len < 0 {
      self.err = true;
      return Err(IOError::Errno(errno::EILSEQ));
    }

    let len = len as usize;
    let p = buffer[..len].as_ptr();

    self.write(p, 1, len).map(|_| ch)
  }

  #[inline]
  pub fn putws(
    &mut self,
    s: &[u32]
  ) -> Result<(), IOError> {
    if !self.writeable() {
      self.err = true;
      return Err(IOError::Errno(errno::EBADF));
    }

    self.wide(1);

    let mut k = 0usize;

    while let Some(c32) = s.get(k).copied() {
      self.putwc(c32)?;

      k += 1;
    }

    Ok(())
  }
}
