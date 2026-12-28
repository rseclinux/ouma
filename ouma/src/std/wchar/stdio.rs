use {
  super::constants::WEOF,
  crate::{
    std::{
      errno,
      stdio::{FILE, constants}
    },
    types::{c_int, wchar_t, wint_t}
  },
  core::{ptr, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_fwide(
  stream: *mut FILE,
  mode: c_int
) -> c_int {
  if let Ok(stream) = unsafe { FILE::from_raw(stream) } {
    stream.lock();

    let result = stream.wide(mode);

    stream.unlock();

    return result;
  }

  0
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetwc(stream: *mut FILE) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return WEOF;
    }
  };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return WEOF;
  }

  let result = stream.getwc();

  stream.unlock();

  match result {
    | Ok(ch) => ch,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      WEOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetwc_unlocked(stream: *mut FILE) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return WEOF;
    }
  };

  if stream.is_narrow_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return WEOF;
  }

  match stream.getwc() {
    | Ok(ch) => ch,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      WEOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fgetws(
  s: *mut wchar_t,
  n: c_int,
  stream: *mut FILE
) -> *mut wchar_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return ptr::null_mut();
    }
  };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return ptr::null_mut();
  }

  let result = stream.getws(s.cast(), n);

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
pub extern "C" fn rs_fgetws_unlocked(
  s: *mut wchar_t,
  n: c_int,
  stream: *mut FILE
) -> *mut wchar_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return ptr::null_mut();
    }
  };

  if stream.is_narrow_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return ptr::null_mut();
  }

  match stream.getws(s.cast(), n) {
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
pub extern "C" fn rs_fputwc(
  c: wchar_t,
  stream: *mut FILE
) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return WEOF;
    }
  };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return WEOF;
  }

  let result = stream.putwc(c as u32);

  stream.unlock();

  match result {
    | Ok(result) => result,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      WEOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputwc_unlocked(
  c: wchar_t,
  stream: *mut FILE
) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return WEOF;
    }
  };

  if stream.is_narrow_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return WEOF;
  }

  match stream.putwc(c as u32) {
    | Ok(result) => result,
    | Err(e) => {
      if let Some(err) = e.get_errno() {
        errno::set_errno(err);
      }
      WEOF
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_fputws(
  s: *const wchar_t,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  let s = unsafe { slice::from_raw_parts(s.cast(), super::rs_wcslen(s)) };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  let result = stream.putws(s);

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
pub extern "C" fn rs_fputws_unlocked(
  s: *const wchar_t,
  stream: *mut FILE
) -> c_int {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return constants::EOF;
    }
  };

  let s = unsafe { slice::from_raw_parts(s.cast(), super::rs_wcslen(s)) };

  if stream.is_narrow_oriented() {
    stream.set_err();

    errno::set_errno(errno::EINVAL);

    return constants::EOF;
  }

  match stream.putws(s) {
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
pub extern "C" fn rs_ungetwc(
  ch: wint_t,
  stream: *mut FILE
) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(_) => {
      return WEOF;
    }
  };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();

    return WEOF;
  }

  let result = stream.ungetwc(ch);

  stream.unlock();

  match result {
    | Ok(ch) => ch,
    | Err(_) => {
      return WEOF;
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ungetwc_unlocked(
  ch: wint_t,
  stream: *mut FILE
) -> wint_t {
  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(_) => {
      return WEOF;
    }
  };

  if stream.is_narrow_oriented() {
    stream.set_err();

    return WEOF;
  }

  match stream.ungetwc(ch) {
    | Ok(ch) => ch,
    | Err(_) => {
      return WEOF;
    }
  }
}
