use {
  super::{BufferMode, FileFlags, FileInner, SeekWhence},
  crate::{
    std::{
      errno,
      stdio::{self, FILE}
    },
    types::c_char
  },
  allocator_api2::{boxed::Box, unsize_box},
  core::{ffi::CStr, ptr}
};

// TODO: someday we will call syscalls from our libc!
unsafe extern "C" {
  fn size_from_fd(fd: i32) -> i64;
  fn get_host_errno() -> i32;
  fn get_oflags_from_string(s: *const c_char) -> i32;
  fn get_fd_flags(fd: i32) -> i32;

  fn open(
    path: *const c_char,
    flags: i32,
    ...
  ) -> i32;
  fn write(
    fd: i32,
    buf: *const core::ffi::c_void,
    count: usize
  ) -> isize;
  fn read(
    fd: i32,
    buf: *mut core::ffi::c_void,
    count: usize
  ) -> isize;
  fn lseek(
    fd: i32,
    offset: i64,
    whence: i32
  ) -> i64;
  fn close(fd: i32) -> i32;
  fn isatty(fd: i32) -> i32;
}

pub(crate) struct FDIO(pub i32);

impl FDIO {
  #[inline]
  pub fn is_terminal(&self) -> bool {
    unsafe { if isatty(self.0) == 1 { true } else { false } }
  }
}

impl FileInner for FDIO {
  #[inline]
  fn close_impl(&mut self) -> Result<(), i32> {
    let r = unsafe { close(self.0) };
    if r < 0 {
      return Err(unsafe { get_host_errno() });
    }
    Ok(())
  }

  #[inline]
  fn read_impl(
    &mut self,
    buf: &mut [u8]
  ) -> Result<usize, i32> {
    let count = unsafe { read(self.0, buf.as_mut_ptr().cast(), buf.len()) };
    if count < 0 {
      return Err(unsafe { get_host_errno() });
    }
    Ok(count as usize)
  }

  #[inline]
  fn seek_impl(
    &mut self,
    offset: i64,
    whence: SeekWhence
  ) -> Result<i64, i32> {
    let r = unsafe { lseek(self.0, offset, whence.into_raw()) };
    if r < 0 {
      return Err(unsafe { get_host_errno() });
    }
    Ok(r)
  }

  #[inline]
  fn write_impl(
    &mut self,
    buf: &[u8]
  ) -> Result<usize, i32> {
    let count = unsafe { write(self.0, buf.as_ptr().cast(), buf.len()) };
    if count < 0 {
      return Err(unsafe { get_host_errno() });
    }
    Ok(count as usize)
  }

  #[inline]
  fn get_fd(&self) -> Result<i32, i32> {
    Ok(self.0)
  }
}

#[unsafe(no_mangle)]
extern "C" fn rs_fopen(
  path: *const c_char,
  mode: *const c_char
) -> *mut FILE {
  if mode.is_null() {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let mode_bytes = unsafe { CStr::from_ptr(mode).to_bytes() };

  let flags = match FileFlags::from_bytes(mode_bytes) {
    | Ok(f) => f,
    | Err(e) => {
      errno::set_errno(e);
      return ptr::null_mut();
    }
  };

  let oflags = unsafe { get_oflags_from_string(mode) };
  if oflags < 0 {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let fd = unsafe { open(path, oflags, 0o666) };
  if fd < 0 {
    errno::set_errno(unsafe { get_host_errno() });
    return ptr::null_mut();
  }

  if flags.is_append() && !flags.can_read() {
    unsafe {
      lseek(fd, 0, stdio::constants::SEEK_END);
    }
  }

  let Ok(boxed) = Box::try_new(FDIO(fd)) else {
    unsafe { close(fd) };
    errno::set_errno(errno::ENOMEM);
    return ptr::null_mut();
  };

  let bufmode =
    if boxed.is_terminal() { BufferMode::Line } else { BufferMode::Full };

  let unsiz: Box<dyn FileInner> = unsize_box!(boxed);

  let fsiz = unsafe { size_from_fd(fd) };
  let fsiz = if fsiz < 1 { stdio::constants::BUFSIZ } else { fsiz as usize };

  let handle = match FILE::new(unsiz, None, fsiz, bufmode, flags) {
    | Ok(h) => h,
    | Err(e) => {
      unsafe { close(fd) };
      errno::set_errno(e);
      return ptr::null_mut();
    }
  };

  match handle.into_raw_boxed() {
    | Ok(h) => h,
    | Err(e) => {
      unsafe { close(fd) };
      errno::set_errno(e);
      ptr::null_mut()
    }
  }
}
