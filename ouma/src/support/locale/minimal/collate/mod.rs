use {
  crate::{
    allocation::borrow::ToOwned,
    std::errno,
    support::locale::{LocaleObject, is_posix_locale},
    types::c_int
  },
  allocation::borrow::Cow,
  core::{cmp::Ordering, ffi}
};

#[derive(Debug)]
pub struct CollateObject<'a> {
  name: Cow<'a, ffi::CStr>
}

impl<'a> CollateObject<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self { name: Cow::Borrowed(c"C") }
  }

  #[inline]
  pub fn get_sortkey_u8(
    &self,
    source: &'a [u8]
  ) -> Cow<'a, [u8]> {
    Cow::Borrowed(&source)
  }

  #[inline]
  pub fn get_sortkey_u32(
    &self,
    source: &'a [u32]
  ) -> Cow<'a, [u32]> {
    Cow::Borrowed(&source)
  }

  #[inline]
  pub fn collate_u8(
    &self,
    lhs: &[u8],
    rhs: &[u8]
  ) -> Ordering {
    lhs.cmp(rhs)
  }

  #[inline]
  pub fn collate_u32(
    &self,
    lhs: &[u32],
    rhs: &[u32]
  ) -> Ordering {
    lhs.cmp(rhs)
  }
}

impl<'a> LocaleObject for CollateObject<'a> {
  #[inline]
  fn setlocale(
    &mut self,
    locale: &ffi::CStr
  ) -> Result<&ffi::CStr, c_int> {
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

impl<'a> Default for CollateObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
