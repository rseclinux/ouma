use {
  crate::{
    allocation::borrow::ToOwned,
    std::errno,
    support::locale::{LocaleObject, is_posix_locale},
    types::{c_char, c_int}
  },
  allocation::borrow::Cow,
  core::ffi
};

#[derive(Debug)]
pub struct MonetaryObject<'a> {
  name: Cow<'a, ffi::CStr>,
  pub mon_decimal_point: Cow<'a, ffi::CStr>,
  pub mon_thousands_sep: Cow<'a, ffi::CStr>,
  pub mon_grouping: [u8; 3],
  pub positive_sign: Cow<'a, ffi::CStr>,
  pub negative_sign: Cow<'a, ffi::CStr>,
  pub currency_symbol: Cow<'a, ffi::CStr>,
  pub frac_digits: c_char,
  pub p_cs_precedes: c_char,
  pub n_cs_precedes: c_char,
  pub p_sep_by_space: c_char,
  pub n_sep_by_space: c_char,
  pub p_sign_posn: c_char,
  pub n_sign_posn: c_char,
  pub int_curr_symbol: [u8; 5],
  pub int_frac_digits: c_char,
  pub int_p_cs_precedes: c_char,
  pub int_n_cs_precedes: c_char,
  pub int_p_sep_by_space: c_char,
  pub int_n_sep_by_space: c_char,
  pub int_p_sign_posn: c_char,
  pub int_n_sign_posn: c_char
}

impl<'a> MonetaryObject<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self {
      name: Cow::Borrowed(c"C"),
      mon_decimal_point: Cow::Borrowed(c""),
      mon_thousands_sep: Cow::Borrowed(c""),
      mon_grouping: [0u8; 3],
      positive_sign: Cow::Borrowed(c""),
      negative_sign: Cow::Borrowed(c""),
      currency_symbol: Cow::Borrowed(c""),
      frac_digits: c_char::MAX,
      p_cs_precedes: c_char::MAX,
      n_cs_precedes: c_char::MAX,
      p_sep_by_space: c_char::MAX,
      n_sep_by_space: c_char::MAX,
      p_sign_posn: c_char::MAX,
      n_sign_posn: c_char::MAX,
      int_curr_symbol: [0u8; 5],
      int_frac_digits: c_char::MAX,
      int_p_cs_precedes: c_char::MAX,
      int_n_cs_precedes: c_char::MAX,
      int_p_sep_by_space: c_char::MAX,
      int_n_sep_by_space: c_char::MAX,
      int_p_sign_posn: c_char::MAX,
      int_n_sign_posn: c_char::MAX
    }
  }

  #[inline]
  pub fn get_decimal_point(&self) -> Option<char> {
    self.mon_decimal_point.to_str().ok()?.chars().nth(0)
  }

  #[inline]
  pub fn get_thousands_sep(&self) -> Option<char> {
    self.mon_thousands_sep.to_str().ok()?.chars().nth(0)
  }

  #[inline]
  pub fn get_negative_sign(&self) -> Option<char> {
    self.negative_sign.to_str().ok()?.chars().nth(0)
  }

  #[inline]
  pub fn get_positive_sign(&self) -> Option<char> {
    self.positive_sign.to_str().ok()?.chars().nth(0)
  }
}

impl<'a> LocaleObject for MonetaryObject<'a> {
  #[inline]
  fn setlocale(
    &mut self,
    locale: &ffi::CStr
  ) -> Result<&ffi::CStr, c_int> {
    self.mon_grouping.fill(0);
    self.int_curr_symbol.fill(0);

    let name = locale.to_str().map_err(|_| errno::EINVAL)?;

    if is_posix_locale(name) {
      return Ok(self.set_to_posix(locale));
    }

    Err(errno::ENOENT)
  }

  #[inline]
  fn set_to_posix(
    &mut self,
    locale: &ffi::CStr
  ) -> &ffi::CStr {
    *self = Self::new();

    self.name = Cow::Owned(locale.to_owned());
    self.name.as_ref()
  }

  #[inline]
  fn get_name(&self) -> &ffi::CStr {
    self.name.as_ref()
  }
}

impl<'a> Default for MonetaryObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
