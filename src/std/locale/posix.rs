use {
  super::*,
  crate::{
    std::errno,
    support::locale,
    types::{c_char, c_int, locale_t}
  },
  allocator_api2::boxed::Box,
  core::{ffi::CStr, ptr}
};

#[inline]
fn newlocale_inner(
  mask: c_int,
  name: *const c_char,
  base: locale_t<'static>
) -> Result<locale_t<'static>, c_int> {
  if mask == 0 || name.is_null() {
    return Err(errno::EINVAL);
  }

  let name = unsafe { CStr::from_ptr(name) };

  let category = if mask == LC_ALL_MASK {
    LC_ALL as usize
  } else {
    mask.trailing_zeros() as usize
  };

  let env: Option<&CStr> = get_from_env(category);

  let name = if name.is_empty() {
    if let Some(e) = env { e } else { c"C" }
  } else {
    name
  };

  let base = if base.is_null() {
    locale::get_thread_locale()
  } else {
    locale::get_real_locale(base)
  };

  let mut newloc =
    Box::try_new(locale::Locale::new()).map_err(|_| errno::ENOMEM)?;

  inherit(&mut newloc.collate, &base.collate);
  inherit(&mut newloc.ctype, &base.ctype);
  inherit(&mut newloc.messages, &base.messages);
  inherit(&mut newloc.monetary, &base.monetary);
  inherit(&mut newloc.numeric, &base.numeric);
  inherit(&mut newloc.time, &base.time);

  if (mask & LC_COLLATE_MASK) != 0 {
    locale::set_slot(&mut newloc.collate, name)?;
  }
  if (mask & LC_CTYPE_MASK) != 0 {
    locale::set_slot(&mut newloc.ctype, name)?;
  }
  if (mask & LC_MESSAGES_MASK) != 0 {
    locale::set_slot(&mut newloc.messages, name)?;
  }
  if (mask & LC_MONETARY_MASK) != 0 {
    locale::set_slot(&mut newloc.monetary, name)?;
  }
  if (mask & LC_NUMERIC_MASK) != 0 {
    locale::set_slot(&mut newloc.numeric, name)?;
  }
  if (mask & LC_TIME_MASK) != 0 {
    locale::set_slot(&mut newloc.time, name)?;
  }

  newloc.update_strings();

  Ok(Box::into_raw(newloc))
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_newlocale(
  mask: c_int,
  locale: *const c_char,
  base: locale_t<'static>
) -> locale_t<'static> {
  match newlocale_inner(mask, locale, base) {
    | Ok(locale) => locale,
    | Err(err) => {
      errno::set_errno(err);
      ptr::null_mut()
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_freelocale(locale: locale_t<'static>) {
  if locale.is_null() || locale == LC_GLOBAL_LOCALE {
    return;
  }

  unsafe { drop(Box::from_raw(locale)) }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_duplocale(locale: locale_t<'static>) -> locale_t<'static> {
  if locale.is_null() {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let newloc = Box::try_new(locale::Locale::new());
  let mut newloc = match newloc {
    | Ok(n) => n,
    | Err(_) => {
      errno::set_errno(errno::ENOMEM);
      return ptr::null_mut();
    }
  };

  let base = locale::get_real_locale(locale);

  inherit(&mut newloc.collate, &base.collate);
  inherit(&mut newloc.ctype, &base.ctype);
  inherit(&mut newloc.messages, &base.messages);
  inherit(&mut newloc.monetary, &base.monetary);
  inherit(&mut newloc.numeric, &base.numeric);
  inherit(&mut newloc.time, &base.time);

  newloc.update_strings();

  Box::into_raw(newloc)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_uselocale(new: locale_t<'static>) -> locale_t<'static> {
  let old = locale::get_thread_locale_ptr();

  if !new.is_null() {
    locale::set_thread_locale_ptr(new);
  }

  old
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_getlocalename_l(
  category: c_int,
  locale: locale_t<'static>
) -> *const c_char {
  if locale.is_null() || category < 0 || category > LC_ALL {
    return ptr::null();
  }

  let locale = locale::get_real_locale(locale);

  locale.querylocale(category)
}
