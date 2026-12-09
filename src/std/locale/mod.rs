use {
  crate::{
    std::stdlib::env,
    support::locale::{self, LocaleObject},
    types::{c_char, c_int, intptr_t, locale_t}
  },
  allocation::{borrow::Cow, ffi::CString, sync::Arc},
  core::{ffi::CStr, ptr}
};

mod available;
pub mod posix;

pub const LC_CTYPE: c_int = 0;
pub const LC_NUMERIC: c_int = 1;
pub const LC_TIME: c_int = 2;
pub const LC_COLLATE: c_int = 3;
pub const LC_MONETARY: c_int = 4;
pub const LC_MESSAGES: c_int = 5;
pub const LC_ALL: c_int = 6;

pub const LC_CTYPE_MASK: c_int = 1 << LC_CTYPE;
pub const LC_NUMERIC_MASK: c_int = 1 << LC_NUMERIC;
pub const LC_TIME_MASK: c_int = 1 << LC_TIME;
pub const LC_COLLATE_MASK: c_int = 1 << LC_COLLATE;
pub const LC_MONETARY_MASK: c_int = 1 << LC_MONETARY;
pub const LC_MESSAGES_MASK: c_int = 1 << LC_MESSAGES;
pub const LC_ALL_MASK: c_int = LC_CTYPE_MASK |
  LC_NUMERIC_MASK |
  LC_TIME_MASK |
  LC_COLLATE_MASK |
  LC_MONETARY_MASK |
  LC_MESSAGES_MASK;

pub const LC_GLOBAL_LOCALE: locale_t = -1 as intptr_t as locale_t;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct lconv {
  pub decimal_point: *mut c_char,
  pub thousands_sep: *mut c_char,
  pub grouping: *mut c_char,
  pub int_curr_symbol: *mut c_char,
  pub currency_symbol: *mut c_char,
  pub mon_decimal_point: *mut c_char,
  pub mon_thousands_sep: *mut c_char,
  pub mon_grouping: *mut c_char,
  pub positive_sign: *mut c_char,
  pub negative_sign: *mut c_char,
  pub int_frac_digits: c_char,
  pub frac_digits: c_char,
  pub p_cs_precedes: c_char,
  pub p_sep_by_space: c_char,
  pub n_cs_precedes: c_char,
  pub n_sep_by_space: c_char,
  pub p_sign_posn: c_char,
  pub n_sign_posn: c_char,
  pub int_p_cs_precedes: c_char,
  pub int_p_sep_by_space: c_char,
  pub int_n_cs_precedes: c_char,
  pub int_n_sep_by_space: c_char,
  pub int_p_sign_posn: c_char,
  pub int_n_sign_posn: c_char
}

unsafe impl Send for lconv {}
unsafe impl Sync for lconv {}

impl lconv {
  #[inline]
  pub const fn new() -> Self {
    Self {
      decimal_point: c".".as_ptr().cast_mut(),
      thousands_sep: c"".as_ptr().cast_mut(),
      grouping: c"".as_ptr().cast_mut(),
      int_curr_symbol: c"".as_ptr().cast_mut(),
      currency_symbol: c"".as_ptr().cast_mut(),
      mon_decimal_point: c"".as_ptr().cast_mut(),
      mon_thousands_sep: c"".as_ptr().cast_mut(),
      mon_grouping: c"".as_ptr().cast_mut(),
      positive_sign: c"".as_ptr().cast_mut(),
      negative_sign: c"".as_ptr().cast_mut(),
      int_frac_digits: c_char::MAX,
      frac_digits: c_char::MAX,
      p_cs_precedes: c_char::MAX,
      p_sep_by_space: c_char::MAX,
      n_cs_precedes: c_char::MAX,
      n_sep_by_space: c_char::MAX,
      p_sign_posn: c_char::MAX,
      n_sign_posn: c_char::MAX,
      int_p_cs_precedes: c_char::MAX,
      int_p_sep_by_space: c_char::MAX,
      int_n_cs_precedes: c_char::MAX,
      int_n_sep_by_space: c_char::MAX,
      int_p_sign_posn: c_char::MAX,
      int_n_sign_posn: c_char::MAX
    }
  }
}

#[inline]
pub(super) fn inherit<T: LocaleObject>(
  lhs: &mut Option<Arc<T>>,
  rhs: &Option<Arc<T>>
) {
  *lhs = rhs.clone();
}

#[inline]
fn inner_getenv<'a>(name: &CStr) -> Option<&'a CStr> {
  let ptr = env::rs_getenv(name.as_ptr());
  if ptr.is_null() { None } else { Some(unsafe { CStr::from_ptr(ptr) }) }
}

#[inline]
pub(super) fn get_from_env<'a>(category: usize) -> Option<&'a CStr> {
  const CATEGORY_NAMES: [&CStr; 7] = [
    c"LC_CTYPE",
    c"LC_NUMERIC",
    c"LC_TIME",
    c"LC_COLLATE",
    c"LC_MONETARY",
    c"LC_MESSAGES",
    c"LC_ALL"
  ];

  if let Some(found) = inner_getenv(CATEGORY_NAMES[category]) {
    return Some(found);
  }

  if let Some(found) = inner_getenv(c"LANG") {
    return Some(found);
  }

  None
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_localeconv() -> *mut lconv {
  let locale = locale::get_thread_locale_ptr();
  rs_localeconv_l(locale)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_localeconv_l(locale: locale_t<'static>) -> *mut lconv {
  let locale: &locale::Locale = locale::get_real_locale(locale);
  locale.localeconv.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_setlocale(
  category: c_int,
  locale: *const c_char
) -> *mut c_char {
  let mut locales: [Option<Cow<'static, CStr>>; 7] = [
    None, // LC_CTYPE
    None, // LC_NUMERIC
    None, // LC_TIME
    None, // LC_COLLATE
    None, // LC_MONETARY
    None, // LC_MESSAGES
    None  // LC_ALL
  ];

  if category < 0 || category > LC_ALL {
    return ptr::null_mut();
  }
  if locale.is_null() {
    return locale::get_global_locale().querylocale(category);
  }

  let locale = unsafe { CStr::from_ptr(locale) };

  let name_bytes = locale.to_bytes();

  if name_bytes.contains(&b'/') {
    for (i, cat) in name_bytes.splitn(6, |&b| b == b'/').enumerate() {
      // .to_bytes() from CStr guarantees that there will be no
      // nul terminator
      let cstr = unsafe { CString::from_vec_unchecked(cat.to_vec()) };
      locales[i] = Some(Cow::Owned(cstr));
    }
  } else {
    if locale.is_empty() {
      locales[category as usize] =
        get_from_env(category as usize).and_then(|c| Some(Cow::Borrowed(c)));
    } else {
      locales[category as usize] = Some(Cow::Borrowed(locale));
    }
  }

  let mut newloc = locale::Locale::new();

  let base = locale::get_global_locale();

  inherit(&mut newloc.collate, &base.collate);
  inherit(&mut newloc.ctype, &base.ctype);
  inherit(&mut newloc.messages, &base.messages);
  inherit(&mut newloc.monetary, &base.monetary);
  inherit(&mut newloc.numeric, &base.numeric);
  inherit(&mut newloc.time, &base.time);

  for (c, lc) in locales.iter().enumerate() {
    if let Some(l) = lc {
      let r = l.as_ref();
      if !available::AVAILABLE_LOCALES.contains(&r) {
        return ptr::null_mut();
      }

      if newloc.setlocale(c as c_int, l).is_err() {
        return ptr::null_mut();
      }
    }
  }

  newloc.update_strings();
  locale::set_global_locale(newloc);

  locale::get_global_locale().querylocale(category)
}
