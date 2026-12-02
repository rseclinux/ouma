use {
  crate::{
    std::{errno, stdlib::constants::MB_LEN_MAX},
    support::{
      format::strfmon::{MonetaryEmitter, inner_strfmon},
      locale::{self, ctype::CtypeObject, monetary::MonetaryObject}
    },
    types::{c_char, c_int, locale_t, size_t, ssize_t}
  },
  core::{
    ascii::Char,
    ffi::{CStr, VaList},
    slice
  }
};

#[derive(Debug)]
struct NarrowEmitter<'a> {
  buffer: &'a mut [u8],
  ctype: &'a CtypeObject<'a>,
  written: usize
}

impl<'a> NarrowEmitter<'a> {
  #[inline]
  pub const fn new(
    s: *mut c_char,
    maxsize: size_t,
    ctype: &'a CtypeObject
  ) -> Self {
    let buffer = if s.is_null() || maxsize == 0 {
      &mut []
    } else {
      unsafe { slice::from_raw_parts_mut(s as *mut u8, maxsize) }
    };
    Self { buffer, ctype, written: 0 }
  }

  #[inline]
  pub fn emit_u8(
    &mut self,
    c: u8
  ) -> Result<(), c_int> {
    if self.written >= self.buffer.len() {
      return Err(errno::E2BIG);
    }

    self.buffer[self.written] = c;
    self.written += 1;

    Ok(())
  }

  #[inline]
  pub fn emit_u32(
    &mut self,
    c: u32
  ) -> Result<(), c_int> {
    let mut buf = [0u8; MB_LEN_MAX];

    let result = (self.ctype.converter.c32tomb)(&mut buf, c);
    if result < 0 {
      return Err(errno::EILSEQ);
    }

    let result = result as usize;
    for i in 0..result {
      self.emit_u8(buf[i])?;
    }

    Ok(())
  }
}

impl<'a> MonetaryEmitter for NarrowEmitter<'a> {
  type FormatChar = u8;

  #[inline]
  fn get_written(&self) -> usize {
    self.written
  }

  #[inline]
  fn unicode_char_len(c: char) -> usize {
    c.len_utf8()
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), c_int> {
    self.emit_u8(c)
  }

  #[inline]
  fn emit_unicode_char(
    &mut self,
    c: char
  ) -> Result<(), c_int> {
    self.emit_u32(c.into())
  }

  #[inline]
  fn emit_ascii_char(
    &mut self,
    c: Char
  ) -> Result<(), c_int> {
    self.emit_u8(c.to_u8())
  }

  #[inline]
  fn emit_str(
    &mut self,
    s: &str
  ) -> Result<(), c_int> {
    for c in s.chars() {
      self.emit_u32(c.into())?;
    }
    Ok(())
  }
}

#[inline]
extern "C" fn vstrfmon(
  s: *mut c_char,
  maxsize: size_t,
  locale: locale_t<'static>,
  format: *const c_char,
  mut ap: VaList
) -> ssize_t {
  let format = unsafe { CStr::from_ptr(format).to_bytes() };
  let locale = locale::get_real_locale(locale);

  get_slot!(ctype, locale.ctype, CtypeObject);
  get_slot!(monetary, locale.monetary, MonetaryObject);

  let mut emitter = NarrowEmitter::new(s, maxsize, ctype);

  let result = inner_strfmon(&mut emitter, monetary, format, &mut ap);

  match result {
    | Ok(r) => (r - 1) as ssize_t,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_strfmon(
  s: *mut c_char,
  maxsize: size_t,
  format: *const c_char,
  ap: ...
) -> ssize_t {
  vstrfmon(s, maxsize, locale::get_thread_locale_ptr(), format, ap)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_strfmon_l(
  s: *mut c_char,
  maxsize: size_t,
  locale: locale_t<'static>,
  format: *const c_char,
  ap: ...
) -> ssize_t {
  vstrfmon(s, maxsize, locale, format, ap)
}
