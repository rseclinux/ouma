use {
  crate::{
    std::{stdio, stdlib, uchar},
    support::{locale, sync::SpinLock},
    types::{
      MBState,
      MBStateLock,
      c_char,
      c_int,
      char32_t,
      mbstate_t,
      size_t,
      wchar_t,
      wint_t
    }
  },
  core::{ptr, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_btowc(c: c_int) -> wint_t {
  static GLOBAL: SpinLock<MBState> = SpinLock::new(MBState::new());

  let mut ps = MBStateLock::Owned(GLOBAL.lock());

  let locale: &locale::Locale =
    locale::get_real_locale(locale::get_thread_locale_ptr());
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  if c == stdio::constants::EOF {
    return super::constants::WEOF;
  }

  let buf: &[u8] = &[c as u8];
  let mut c32: char32_t = 0;

  if (ctype.converter.mbtoc32)(&mut c32, buf, &mut ps) != 1 {
    return super::constants::WEOF;
  }

  c32 as wint_t
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mbrlen(
  s: *const c_char,
  n: size_t,
  ps: *mut mbstate_t
) -> size_t {
  static GLOBAL: SpinLock<MBState> = SpinLock::new(MBState::new());
  let mut ps = if !ps.is_null() {
    MBStateLock::Borrowed(unsafe { &mut *ps })
  } else {
    MBStateLock::Owned(GLOBAL.lock())
  };

  let locale: &locale::Locale =
    locale::get_real_locale(locale::get_thread_locale_ptr());
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let s = if s.is_null() {
    &[0u8]
  } else {
    unsafe { slice::from_raw_parts(s as *const u8, n) }
  };
  let mut c32: char32_t = 0;

  let l = (ctype.converter.mbtoc32)(&mut c32, s, &mut ps);
  if l >= 0 && c32 == '\0' as char32_t {
    return 0;
  }
  l as usize
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mbrtowc(
  pwc: *mut wchar_t,
  s: *const c_char,
  n: size_t,
  ps: *mut mbstate_t
) -> size_t {
  uchar::rs_mbrtoc32(pwc as *mut char32_t, s, n, ps)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mbsinit(ps: *const mbstate_t) -> c_int {
  if ps.is_null() {
    c_int::from(true)
  } else {
    let ps = unsafe { *ps as MBState };
    c_int::from(ps.is_initial())
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mbsrtowcs(
  dst: *mut wchar_t,
  src: *mut *const c_char,
  nms: size_t,
  ps: *mut mbstate_t
) -> size_t {
  rs_mbsnrtowcs(dst, src, size_t::MAX, nms, ps)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mbsnrtowcs(
  dst: *mut wchar_t,
  src: *mut *const c_char,
  nmc: size_t,
  nms: size_t,
  ps: *mut mbstate_t
) -> size_t {
  static GLOBAL: SpinLock<MBState> = SpinLock::new(MBState::new());
  let mut ps = if !ps.is_null() {
    MBStateLock::Borrowed(unsafe { &mut *ps })
  } else {
    MBStateLock::Owned(GLOBAL.lock())
  };

  let locale: &locale::Locale =
    locale::get_real_locale(locale::get_thread_locale_ptr());
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let src_ptr = unsafe { *src as *const u8 };
  let (mut s_converted, mut d_converted) = (0usize, 0usize);

  while s_converted < nmc && (dst.is_null() || d_converted < nms) {
    let rem_bytes = nmc - s_converted;
    let in_slice = unsafe {
      slice::from_raw_parts(
        src_ptr.add(s_converted),
        rem_bytes.min(stdlib::constants::MB_LEN_MAX)
      )
    };

    let mut c32: char32_t = 0;
    let result = (ctype.converter.mbtoc32)(&mut c32, in_slice, &mut ps);

    if result == -1 {
      if !dst.is_null() {
        unsafe { *src = src_ptr.add(s_converted).cast() };
      }
      return -1isize as usize;
    }

    if result == -2 {
      if !dst.is_null() {
        unsafe { *src = src_ptr.add(nmc).cast() };
      }
      return d_converted;
    }

    if !dst.is_null() {
      unsafe { *dst.add(d_converted) = c32 as wchar_t };
    }

    if result == 0 || c32 == 0 {
      if !dst.is_null() {
        unsafe { *src = ptr::null() };
      }
      return d_converted;
    }

    d_converted += 1;
    s_converted += result as usize;
  }

  if !dst.is_null() {
    unsafe { *src = src_ptr.add(s_converted).cast() };
  }

  d_converted
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_wcrtomb(
  s: *mut c_char,
  wc: wchar_t,
  ps: *mut mbstate_t
) -> size_t {
  uchar::rs_c32rtomb(s, wc as char32_t, ps)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_wcsrtombs(
  dst: *mut c_char,
  src: *mut *const wchar_t,
  nms: size_t,
  ps: *mut mbstate_t
) -> size_t {
  rs_wcsnrtombs(dst, src, size_t::MAX, nms, ps)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_wcsnrtombs(
  dst: *mut c_char,
  src: *mut *const wchar_t,
  nmc: size_t,
  nms: size_t,
  _: *mut mbstate_t
) -> size_t {
  let locale: &locale::Locale =
    locale::get_real_locale(locale::get_thread_locale_ptr());
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let src_ptr = unsafe { *src };
  let (mut s_converted, mut d_converted) = (0usize, 0usize);

  while s_converted != nmc && (dst.is_null() || d_converted < nms) {
    let c32: char32_t = unsafe { *src_ptr.add(s_converted) as char32_t };
    let rem = nms.wrapping_sub(d_converted);

    let result = if dst.is_null() {
      let mut buf = [0u8; stdlib::constants::MB_LEN_MAX];
      (ctype.converter.c32tomb)(buf.as_mut_slice(), c32)
    } else if rem >= ctype.converter.mb_cur_max {
      let out = unsafe {
        slice::from_raw_parts_mut(
          dst.add(d_converted) as *mut u8,
          rem.min(stdlib::constants::MB_LEN_MAX)
        )
      };
      (ctype.converter.c32tomb)(out, c32)
    } else {
      let mut buf = [0u8; stdlib::constants::MB_LEN_MAX];
      let l = (ctype.converter.c32tomb)(buf.as_mut_slice(), c32);
      if l > 0 && (l as usize) > rem {
        break;
      }
      if l >= 0 {
        unsafe {
          ptr::copy_nonoverlapping(
            buf.as_ptr(),
            dst.add(d_converted) as *mut u8,
            l as usize
          );
        }
      }
      l
    };

    if result < 0 {
      if !dst.is_null() {
        unsafe { *src = src_ptr.add(s_converted) };
      }
      return -1isize as size_t;
    }

    if c32 == 0 {
      if !dst.is_null() {
        unsafe { *src = ptr::null() };
      }
      return d_converted;
    }

    d_converted += result as usize;
    s_converted += 1;
  }

  if !dst.is_null() {
    unsafe { *src = src_ptr.add(s_converted) };
  }

  d_converted
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_wctob(c: wint_t) -> c_int {
  let locale: &locale::Locale =
    locale::get_real_locale(locale::get_thread_locale_ptr());
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let mut buf = [0 as u8; stdlib::constants::MB_LEN_MAX];

  if (ctype.converter.c32tomb)(&mut buf, c as char32_t) != 1 {
    return stdio::constants::EOF;
  }

  buf[0] as c_int
}
