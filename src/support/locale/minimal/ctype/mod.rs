use {
  crate::{
    allocation::borrow::ToOwned,
    std::errno,
    support::locale::{LocaleObject, is_posix_locale},
    types::{c_int, c_schar, char32_t, mbstate_t, size_t, ssize_t}
  },
  allocation::borrow::Cow,
  core::ffi
};

#[derive(Debug)]
pub struct CaseMapObject {
  pub isalnum: fn(u32) -> bool,
  pub isalpha: fn(u32) -> bool,
  pub isblank: fn(u32) -> bool,
  pub iscntrl: fn(u32) -> bool,
  pub isdigit: fn(u32) -> bool,
  pub isgraph: fn(u32) -> bool,
  pub islower: fn(u32) -> bool,
  pub isprint: fn(u32) -> bool,
  pub ispunct: fn(u32) -> bool,
  pub isspace: fn(u32) -> bool,
  pub isupper: fn(u32) -> bool,
  pub isxdigit: fn(u32) -> bool,
  pub tolower: fn(u32) -> u32,
  pub toupper: fn(u32) -> u32
}

#[derive(Debug)]
pub struct ConverterObject<'a> {
  pub codeset: &'a ffi::CStr,
  pub mb_cur_max: size_t,
  pub c32tomb: fn(&mut [u8], char32_t) -> ssize_t,
  pub mbtoc32: fn(&mut char32_t, &[u8], &mut mbstate_t) -> ssize_t,
  pub wcwidth: fn(u32) -> i32
}

fn c32tomb(
  s: &mut [u8],
  c32: char32_t
) -> ssize_t {
  if c32 > c_schar::MAX as char32_t {
    errno::set_errno(errno::EILSEQ);
    return -1;
  }
  s[0] = c32 as u8;
  1
}

fn mbtoc32(
  pc32: &mut char32_t,
  s: &[u8],
  ps: &mut mbstate_t
) -> ssize_t {
  if s.len() < 1 {
    return -2;
  }
  if s[0] > c_schar::MAX as u8 || s.is_empty() {
    errno::set_errno(errno::EILSEQ);
    return -1;
  }
  *pc32 = s[0] as char32_t;
  ps.reset();
  1
}

fn wcwidth(c: u32) -> i32 {
  if c == 0 {
    return 0;
  }

  if c >= ' ' as u32 && c <= '~' as u32 {
    return 1;
  }

  if (c >= '\0' as u32 && c < ' ' as u32) || c == 0x7f || c == '\0' as u32 {
    return -1;
  }

  -1
}

fn isalnum(c: u32) -> bool {
  (c >= '0' as u32 && c <= '9' as u32) ||
    (c >= 'A' as u32 && c <= 'Z' as u32) ||
    (c >= 'a' as u32 && c <= 'z' as u32)
}

fn isalpha(c: u32) -> bool {
  (c >= 'A' as u32 && c <= 'Z' as u32) || (c >= 'a' as u32 && c <= 'z' as u32)
}

fn isblank(c: u32) -> bool {
  c == '\t' as u32 || c == ' ' as u32
}

fn iscntrl(c: u32) -> bool {
  (c >= '\0' as u32 && c < ' ' as u32) || c == 0x7f
}

fn isdigit(c: u32) -> bool {
  c >= '0' as u32 && c <= '9' as u32
}

fn isgraph(c: u32) -> bool {
  c >= '!' as u32 && c <= '~' as u32
}

fn islower(c: u32) -> bool {
  c >= 'a' as u32 && c <= 'z' as u32
}

fn isprint(c: u32) -> bool {
  c >= ' ' as u32 && c <= '~' as u32
}

fn ispunct(c: u32) -> bool {
  (c >= '!' as u32 && c <= '/' as u32) ||
    (c >= ':' as u32 && c <= '@' as u32) ||
    (c >= '[' as u32 && c <= '`' as u32) ||
    (c >= '{' as u32 && c <= '~' as u32)
}

fn isspace(c: u32) -> bool {
  (c >= '\t' as u32 && c <= '\r' as u32) || c == ' ' as u32
}

fn isupper(c: u32) -> bool {
  c >= 'A' as u32 && c <= 'Z' as u32
}

fn isxdigit(c: u32) -> bool {
  (c >= '0' as u32 && c <= '9' as u32) ||
    (c >= 'A' as u32 && c <= 'F' as u32) ||
    (c >= 'a' as u32 && c <= 'f' as u32)
}

pub fn tolower(c: u32) -> u32 {
  if c >= 'A' as u32 && c <= 'Z' as u32 {
    return c - 'A' as u32 + 'a' as u32;
  }
  c
}

pub fn toupper(c: u32) -> u32 {
  if c >= 'a' as u32 && c <= 'z' as u32 {
    return c - 'a' as u32 + 'A' as u32;
  }
  c
}

const CONVERTER: ConverterObject = ConverterObject {
  codeset: c"US-ASCII",
  mb_cur_max: 1,
  mbtoc32: mbtoc32,
  c32tomb: c32tomb,
  wcwidth: wcwidth
};

const CASEMAP: CaseMapObject = CaseMapObject {
  isalnum: isalnum,
  isalpha: isalpha,
  isblank: isblank,
  iscntrl: iscntrl,
  isdigit: isdigit,
  isgraph: isgraph,
  islower: islower,
  isprint: isprint,
  ispunct: ispunct,
  isspace: isspace,
  isupper: isupper,
  isxdigit: isxdigit,
  tolower: tolower,
  toupper: toupper
};

#[derive(Debug)]
pub struct CtypeObject<'a> {
  name: Cow<'a, ffi::CStr>,
  pub casemap: CaseMapObject,
  pub converter: ConverterObject<'a>
}

impl<'a> CtypeObject<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self { name: Cow::Borrowed(c"C"), casemap: CASEMAP, converter: CONVERTER }
  }
}

impl<'a> LocaleObject for CtypeObject<'a> {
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

impl<'a> Default for CtypeObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
