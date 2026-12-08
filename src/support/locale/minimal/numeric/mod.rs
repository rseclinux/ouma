use {
  crate::{
    allocation::borrow::ToOwned,
    std::errno,
    support::locale::{LocaleObject, is_posix_locale},
    types::c_int
  },
  allocation::borrow::Cow,
  core::ffi
};

#[derive(Debug)]
pub struct NumericObject<'a> {
  name: Cow<'a, ffi::CStr>,
  pub decimal_point: Cow<'a, ffi::CStr>,
  pub thousands_sep: Cow<'a, ffi::CStr>,
  pub grouping: [u8; 3]
}

impl<'a> NumericObject<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self {
      name: Cow::Borrowed(c"C"),
      decimal_point: Cow::Borrowed(c"."),
      thousands_sep: Cow::Borrowed(c""),
      grouping: [0; 3]
    }
  }

  #[inline]
  pub fn get_decimal_point(&self) -> Option<char> {
    self.decimal_point.to_str().ok()?.chars().nth(0)
  }

  #[inline]
  pub fn get_thousands_sep(&self) -> Option<char> {
    self.thousands_sep.to_str().ok()?.chars().nth(0)
  }
}

impl<'a> LocaleObject for NumericObject<'a> {
  #[inline]
  fn setlocale(
    &mut self,
    locale: &ffi::CStr
  ) -> Result<&ffi::CStr, c_int> {
    self.grouping.fill(0);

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

impl<'a> Default for NumericObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
