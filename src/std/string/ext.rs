use {
  super::static_data,
  crate::{
    support::{locale, string::verscmp::verscmp},
    types::{c_char, c_int, locale_t}
  },
  core::{ptr, slice, str}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_strcasestr(
  haystack: *const c_char,
  needle: *const c_char
) -> *mut c_char {
  rs_strcasestr_l(haystack, needle, locale::get_thread_locale_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_strcasestr_l(
  haystack: *const c_char,
  needle: *const c_char,
  locale: locale_t<'static>
) -> *mut c_char {
  let nlen = super::rs_strlen(needle);

  if nlen == 0 {
    return haystack.cast_mut();
  }

  let locale = locale::get_real_locale(locale);

  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let hlen = super::rs_strlen(haystack);
  let h = unsafe {
    str::from_utf8_unchecked(slice::from_raw_parts(haystack as *const u8, hlen))
  };
  let n = unsafe {
    str::from_utf8_unchecked(slice::from_raw_parts(needle as *const u8, nlen))
  };

  for (i, _) in h.char_indices() {
    let mut hc = h[i..].chars();
    let found = n.chars().all(|x| match hc.next() {
      | Some(y) => {
        (ctype.casemap.tolower)(x as u32) == (ctype.casemap.tolower)(y as u32)
      },
      | None => false
    });
    if found {
      let res = &h[i..];
      return res.as_ptr().cast_mut().cast();
    }
  }

  ptr::null_mut()
}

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
