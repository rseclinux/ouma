use {
  crate::{
    support::string::verscmp::verscmp,
    types::{c_int, wchar_t}
  },
  core::slice
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_wcsverscmp(
  s1: *const wchar_t,
  s2: *const wchar_t
) -> c_int {
  if s1 == s2 {
    return 0;
  }

  let s1 = unsafe {
    slice::from_raw_parts(s1 as *const u32, super::rs_wcslen(s1) + 1)
  };
  let s2 = unsafe {
    slice::from_raw_parts(s2 as *const u32, super::rs_wcslen(s2) + 1)
  };

  verscmp(s1, s2)
}
