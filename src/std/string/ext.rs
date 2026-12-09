use {
  super::static_data,
  crate::{
    support::string::verscmp::verscmp,
    types::{c_char, c_int}
  },
  core::{ptr, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_strverscmp(
  s1: *const c_char,
  s2: *const c_char
) -> c_int {
  if s1 == s2 {
    return 0;
  }

  let s1 =
    unsafe { slice::from_raw_parts(s1 as *const u8, super::rs_strlen(s1) + 1) };
  let s2 =
    unsafe { slice::from_raw_parts(s2 as *const u8, super::rs_strlen(s2) + 1) };

  verscmp(s1, s2)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_strerrorname_np(num: c_int) -> *const c_char {
  if let Some(e) = static_data::ERRNO_NAMES.get(num as usize) {
    e.as_ptr()
  } else {
    ptr::null()
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_strerrordesc_np(num: c_int) -> *const c_char {
  if let Some(e) = static_data::ERRNO_DESCRIPTIONS.get(num as usize) {
    e.as_ptr()
  } else {
    ptr::null()
  }
}
