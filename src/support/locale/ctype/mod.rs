pub mod casemap;
pub mod converter;

use {
  super::LocaleObject,
  crate::{std::errno, support::locale::canonicalize_locale, types::c_int},
  allocation::borrow::{Cow, ToOwned},
  core::ffi
};

#[derive(Debug)]
pub struct CtypeObject<'a> {
  name: Cow<'a, ffi::CStr>,
  pub casemap: casemap::CaseMapObject,
  pub converter: converter::ConverterObject<'a>
}

impl<'a> CtypeObject<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self {
      name: Cow::Borrowed(c"C"),
      casemap: casemap::ascii::CASEMAP_ASCII,
      converter: converter::ascii::CONVERTER_ASCII
    }
  }
}

impl<'a> LocaleObject for CtypeObject<'a> {
  #[inline]
  fn setlocale(
    &mut self,
    locale: &ffi::CStr
  ) -> Result<&ffi::CStr, c_int> {
    if locale == c"C" || locale == c"POSIX" {
      return Ok(self.set_to_posix(locale));
    }

    let name = locale.to_str().map_err(|_| errno::EINVAL)?;

    // Special case: en_US but with ASCII only
    if name == "en_US" {
      self.name = Cow::Owned(locale.to_owned());
      self.casemap = casemap::ascii::CASEMAP_ASCII;
      self.converter = converter::ascii::CONVERTER_ASCII;

      return Ok(&self.name);
    }

    let (lang, codeset) = canonicalize_locale(name);

    let codeset = match codeset {
      | Some(codeset) => codeset,
      | None => return Err(errno::ENOENT)
    };

    if codeset.is_empty() {
      return Err(errno::ENOENT);
    }

    if lang == "C" || lang == "POSIX" || lang.is_empty() {
      self.casemap = casemap::ascii::CASEMAP_ASCII;
    } else {
      self.casemap = casemap::icu::CASEMAP_ICU;
    }

    for c in converter::AVAILABLE_CONVERTERS {
      if c.name == codeset {
        self.name = Cow::Owned(locale.to_owned());
        self.converter = c.converter;

        return Ok(&self.name);
      }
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

impl<'a> Default for CtypeObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
