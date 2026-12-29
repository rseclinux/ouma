use {
  crate::{
    std::errno,
    support::stdio::{FileHandle, IOError, SeekWhence},
    types::{c_char, c_int, c_long, mbstate_t, off_t, size_t}
  },
  core::{
    ffi::{CStr, c_void},
    mem,
    ptr,
    sync::atomic::Ordering
  }
};

pub mod constants;
pub mod printf;
pub mod scanf;
pub mod streams;
pub mod unlocked;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct FilePos {
  pub mbstate: mbstate_t,
  pub offset: off_t
}

pub type fpos_t = FilePos;
pub type FILE = FileHandle;

#[unsafe(no_mangle)]
pub extern "C" fn rs_clearerr(stream: *mut FILE) {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();

    stream.clearerr();

    stream.unlock();
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fclose(stream: *mut FILE) -> c_int {
  let mut stream = match unsafe { FILE::from_raw_boxed(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  if stream.is_pipe() {
    errno::set_errno(errno::EINVAL);
    return constants::EOF;
  }

  let result = stream.close();

  stream.set_closed();

  drop(stream);

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      constants::EOF
    }
  }
}

pub extern "C" fn rs_fcloseall() -> c_int {
  // TODO: close everything
  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_feof(stream: *mut FILE) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();

    let result = stream.eof();

    stream.unlock();

    return result;
  }

  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ferror(stream: *mut FILE) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();

    let result = stream.error();

    stream.unlock();

    return result;
  }

  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fflush(stream: *mut FILE) -> c_int {
  if stream.is_null() {
    return rs_fcloseall();
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  stream.lock();

  let result = stream.flush();

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetc(stream: *mut FILE) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.getc();

  stream.unlock();

  match result {
    | Ok(ch) => ch as c_int,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetpos(
  stream: *mut FILE,
  pos: *mut fpos_t
) -> c_int {
  if pos.is_null() {
    return -1;
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  let pos = unsafe { &mut *pos };

  stream.lock();

  let result = stream.getpos(pos);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgets(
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

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return ptr::null_mut();
  }

  let result = stream.gets(s.cast(), n);

  stream.unlock();

  match result {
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
pub extern "C" fn rs_fileno(stream: *mut FILE) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  stream.lock();

  let result = stream.fileno();

  stream.unlock();

  match result {
    | Ok(fd) => fd,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputc(
  c: c_int,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.putc(c as u8);

  stream.unlock();

  match result {
    | Ok(result) => result as c_int,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputs(
  s: *const c_char,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  let s = unsafe { CStr::from_ptr(s) };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.puts(s);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fread(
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

  stream.lock();

  let result = stream.read(ptr.cast(), size, count);

  stream.unlock();

  match result {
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
pub extern "C" fn rs_fseek(
  stream: *mut FILE,
  offset: c_long,
  whence: c_int
) -> c_int {
  const _: () = assert!(
    mem::size_of::<c_long>() <= mem::size_of::<off_t>(),
    "ABI mismatch: c_long is wider than off_t"
  );
  rs_fseeko(stream, offset as off_t, whence)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fseeko(
  stream: *mut FILE,
  offset: off_t,
  whence: c_int
) -> c_int {
  let Ok(whence) = SeekWhence::from_raw(whence) else {
    errno::set_errno(errno::EINVAL);
    return -1;
  };

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  stream.lock();

  let result = stream.seek(offset, whence);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fsetpos(
  stream: *mut FILE,
  pos: *const fpos_t
) -> c_int {
  if pos.is_null() {
    return -1;
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  let pos = unsafe { &*pos };

  stream.lock();

  let result = stream.setpos(pos);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ftell(stream: *mut FILE) -> c_long {
  const _: () = assert!(
    mem::size_of::<c_long>() <= mem::size_of::<off_t>(),
    "ABI mismatch: c_long is wider than off_t"
  );
  rs_ftello(stream) as c_long
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ftello(stream: *mut FILE) -> off_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  stream.lock();

  let result = stream.tell();

  stream.unlock();

  match result {
    | Ok(off) => off,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fwrite(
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

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return 0;
  }

  stream.wide(-1);

  let result = stream.write(ptr.cast(), size, count);

  stream.unlock();

  match result {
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
pub extern "C" fn rs_getw(stream: *mut FILE) -> c_int {
  let mut x: c_int = 0;
  let p: *mut c_int = &mut x;
  if rs_fread(p as *mut c_void, mem::size_of::<c_int>(), 1, stream) == 1 {
    x
  } else {
    constants::EOF
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_puts(s: *const c_char) -> c_int {
  let stream = match unsafe {
    FILE::from_raw(streams::rs_stdout.load(Ordering::SeqCst))
  } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  let s = unsafe { CStr::from_ptr(s) };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.puts_(s);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      constants::EOF
    }
  }
}

pub extern "C" fn rs_putw(
  w: c_int,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  let p: *const c_int = &w;

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.write(p.cast(), mem::size_of::<c_int>(), 1);

  stream.unlock();

  match result {
    | Ok(result) => c_int::try_from(result).unwrap_or(c_int::MAX),
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      constants::EOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_rewind(stream: *mut FILE) {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();

    stream.rewind();

    stream.unlock();
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_setvbuf(
  stream: *mut FILE,
  buf: *mut c_char,
  mode: c_int,
  size: size_t
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  stream.lock();

  let result = stream.setvbuf(buf.cast(), size, mode);

  stream.unlock();

  match result {
    | Ok(()) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ungetc(
  ch: c_int,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(_) => {
      return constants::EOF;
    }
  };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();

    return constants::EOF;
  }

  let result = stream.ungetc(ch);

  stream.unlock();

  match result {
    | Ok(ch) => ch as c_int,
    | Err(_) => {
      return constants::EOF;
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_flockfile(stream: *mut FILE) {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ftrylockfile(stream: *mut FILE) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    if stream.trylock() {
      return 0;
    }
  }

  -1
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_funlockfile(stream: *mut FILE) {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.unlock();
  }
}
