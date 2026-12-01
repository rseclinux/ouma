use {
  crate::{
    std::{errno, string},
    types::c_char
  },
  core::{ptr, slice}
};

// TODO: move this to limits.h
const PATH_MAX: usize = 4096;

#[unsafe(no_mangle)]
pub extern "C" fn rs___xpg_basename(path: *mut c_char) -> *mut c_char {
  if path.is_null() || unsafe { *path as u8 == b'\0' } {
    return c".".as_ptr().cast_mut();
  }

  let p = unsafe {
    slice::from_raw_parts_mut(path as *mut u8, string::rs_strlen(path) + 1)
  };

  let mut e = p.len() - 2;

  while e > 0 && p[e] == b'/' {
    e -= 1;
  }

  if e == 0 && p[e] == b'/' {
    return c"/".as_ptr().cast_mut();
  }

  let mut start = e;

  while start > 0 && p[start - 1] != b'/' {
    start -= 1;
  }

  let len = e - start + 1;

  if len >= PATH_MAX {
    errno::set_errno(errno::ENAMETOOLONG);
    return ptr::null_mut();
  }

  p[e + 1] = b'\0';

  let result = &mut p[start..];

  result.as_mut_ptr().cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_dirname(path: *mut c_char) -> *mut c_char {
  if path.is_null() || unsafe { *path as u8 == b'\0' } {
    return c".".as_ptr().cast_mut();
  }

  let p = unsafe {
    slice::from_raw_parts_mut(path as *mut u8, string::rs_strlen(path) + 1)
  };

  let mut e = p.len() - 2;

  while e > 0 && p[e] == b'/' {
    e -= 1;
  }

  while e > 0 && p[e] != b'/' {
    e -= 1;
  }

  if e == 0 {
    return if p[e] == b'/' {
      c"/".as_ptr().cast_mut()
    } else {
      c".".as_ptr().cast_mut()
    };
  } else {
    loop {
      if !(e > 0 && p[e] == b'/') {
        break;
      }
      e -= 1;
    }
  }

  let len = e + 1;
  if len >= PATH_MAX {
    errno::set_errno(errno::ENAMETOOLONG);
    return ptr::null_mut();
  }

  p[len] = b'\0';

  let result = &mut p[..len];

  result.as_mut_ptr().cast()
}
