use {
  super::FILE,
  crate::{
    std::errno,
    support::stdio::IOError,
    types::{c_char, c_int, size_t}
  },
  core::{
    ffi::{CStr, c_void},
    ptr,
    sync::atomic::Ordering
  }
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_clearerr_unlocked(stream: *mut FILE) {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.clearerr();
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_feof_unlocked(stream: *mut FILE) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    return stream.eof();
  }

  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ferror_unlocked(stream: *mut FILE) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    return stream.error();
  }

  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fflush_unlocked(stream: *mut FILE) -> c_int {
  if stream.is_null() {
    return super::rs_fcloseall();
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  match stream.flush() {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      super::constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetc_unlocked(stream: *mut FILE) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    return super::constants::EOF;
  }

  match stream.getc() {
    | Ok(ch) => ch as c_int,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      super::constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgets_unlocked(
  s: *mut c_char,
  n: c_int,
  stream: *mut FILE
) -> *mut c_char {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return ptr::null_mut();
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    return ptr::null_mut();
  }

  match stream.gets(s.cast(), n) {
    | Ok(result) => result.cast(),
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      ptr::null_mut()
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fileno_unlocked(stream: *mut FILE) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  match stream.fileno() {
    | Ok(fd) => fd,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputc_unlocked(
  c: c_int,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return super::constants::EOF;
  }

  match stream.putc(c as u8) {
    | Ok(result) => result as c_int,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      super::constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputs_unlocked(
  s: *const c_char,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  let s = unsafe { CStr::from_ptr(s) };

  if stream.is_wide_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return super::constants::EOF;
  }

  match stream.puts(s) {
    | Ok(result) => result,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      super::constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fread_unlocked(
  ptr: *mut c_void,
  size: size_t,
  count: size_t,
  stream: *mut FILE
) -> size_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return 0;
    }
  };

  match stream.read(ptr.cast(), size, count) {
    | Ok(n) => n,
    | Err(IOError::EndOfFile) => 0,
    | Err(IOError::Errno(e)) => {
      errno::set_errno(e);
      0
    },
    | Err(IOError::Partial(n, e)) => {
      if let Some(err) = e {
        errno::set_errno(err);
      }
      n
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fwrite_unlocked(
  ptr: *const c_void,
  size: size_t,
  count: size_t,
  stream: *mut FILE
) -> size_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return 0;
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return 0;
  }

  stream.wide(-1);

  match stream.write(ptr.cast(), size, count) {
    | Ok(n) => n,
    | Err(IOError::EndOfFile) => 0,
    | Err(IOError::Errno(e)) => {
      errno::set_errno(e);
      0
    },
    | Err(IOError::Partial(n, e)) => {
      if let Some(err) = e {
        errno::set_errno(err);
      }
      n
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_puts_unlocked(s: *const c_char) -> c_int {
  let stream = match unsafe {
    FILE::from_raw(super::streams::rs_stdout.load(Ordering::SeqCst))
  } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return 0;
  }

  let s = unsafe { CStr::from_ptr(s) };

  match stream.puts_(s) {
    | Ok(result) => result,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      super::constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ungetc_unlocked(
  ch: c_int,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(_) => {
      return super::constants::EOF;
    }
  };

  if stream.is_wide_oriented() {
    stream.set_err();

    return super::constants::EOF;
  }

  match stream.ungetc(ch) {
    | Ok(ch) => ch as c_int,
    | Err(_) => {
      return super::constants::EOF;
    }
  }
}
