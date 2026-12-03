use {
  super::Consumer,
  crate::{
    std::stdlib,
    support::{
      format::error::FormatError,
      locale::ctype::CtypeObject,
      traits::char::{CharToAscii, CharToUnicode}
    }
  },
  core::slice,
  num_traits::ConstZero
};

pub trait SChar:
  Into<CharToAscii> + CharToUnicode + PartialEq + ConstZero + Copy {
}
impl<T: Into<CharToAscii> + CharToUnicode + PartialEq + ConstZero + Copy> SChar
  for T
{
}

#[derive(Debug)]
pub struct StringConsumer<'a, T> {
  buffer: &'a [T],
  consumed: usize,
  converted: usize,
  multibyte: [u8; stdlib::constants::MB_LEN_MAX],
  pending: usize,
  pending_len: usize,
  ctype: &'a CtypeObject<'a>
}

impl<'a, T: SChar> StringConsumer<'a, T> {
  #[inline]
  pub const unsafe fn new(
    ptr: *const T,
    len: usize,
    ctype: &'a CtypeObject
  ) -> Self {
    let buffer = unsafe { slice::from_raw_parts(ptr, len) };
    Self {
      buffer,
      consumed: 0,
      converted: 0,
      multibyte: [0u8; stdlib::constants::MB_LEN_MAX],
      pending: 0,
      pending_len: 0,
      ctype
    }
  }

  #[inline]
  pub fn consume(&mut self) -> Result<T, FormatError> {
    match self.buffer.get(self.consumed) {
      | Some(&ch) => {
        self.consumed += 1;
        Ok(ch)
      },
      | None => Err(FormatError::EndOfFile)
    }
  }

  #[inline]
  pub fn vomit(
    &mut self,
    _: T
  ) -> Result<(), FormatError> {
    debug_assert!(self.consumed > 0);
    debug_assert!(self.consumed <= self.buffer.len());
    self.consumed -= 1;
    Ok(())
  }

  #[inline]
  pub fn get_converted(&self) -> usize {
    self.converted
  }

  #[inline]
  pub fn increase_converted(&mut self) {
    self.converted += 1;
  }

  #[inline]
  pub fn get_read(&self) -> usize {
    self.consumed
  }
}

impl<'a> Consumer for StringConsumer<'a, u32> {
  type FormatChar = u32;

  #[inline]
  fn consume(&mut self) -> Result<Self::FormatChar, FormatError> {
    self.consume()
  }

  #[inline]
  fn consume_u8(&mut self) -> Result<u8, FormatError> {
    if self.pending < self.pending_len {
      let b = self.multibyte[self.pending];
      self.pending += 1;
      return Ok(b);
    }
    if self.consumed >= self.buffer.len() {
      return Err(FormatError::EndOfFile);
    }
    let c32 = self.buffer[self.consumed];
    let ret = (self.ctype.converter.c32tomb)(&mut self.multibyte, c32);
    if ret <= 0 {
      return Err(FormatError::InvalidSequence);
    }
    self.consumed += 1;
    self.pending_len = ret as usize;
    self.pending = 1;
    Ok(self.multibyte[0])
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    self.consume()
  }

  #[inline]
  fn vomit(
    &mut self,
    ch: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.vomit(ch)
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    _ch: u8
  ) -> Result<(), FormatError> {
    if self.pending > 0 {
      self.pending -= 1;
      return Ok(());
    }
    debug_assert!(self.pending_len > 0);
    debug_assert!(self.consumed > 0);
    if self.pending_len > 0 {
      self.consumed -= 1;
      self.pending_len = 0;
    }
    Ok(())
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    self.vomit(ch)
  }

  #[inline]
  fn get_converted(&self) -> usize {
    self.converted
  }

  #[inline]
  fn increase_converted(&mut self) {
    self.converted += 1;
  }

  #[inline]
  fn get_read(&self) -> usize {
    self.consumed
  }
}

impl<'a> Consumer for StringConsumer<'a, u8> {
  type FormatChar = u8;

  #[inline]
  fn consume(&mut self) -> Result<Self::FormatChar, FormatError> {
    self.consume()
  }

  #[inline]
  fn consume_u8(&mut self) -> Result<u8, FormatError> {
    self.consume()
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    if self.consumed < self.buffer.len() {
      let s = &self.buffer[self.consumed..];

      if (s[0] & 0x80) == 0 {
        let ch = s[0] as u32;
        self.consumed += 1;
        return Ok(ch);
      }

      let mut bytes = 1usize;

      let offset = 0usize;
      while let Some(ch) = s.get(offset) &&
        offset < 4
      {
        if (ch & 0xe0) == 0xc0 {
          bytes += 1;
          break;
        } else if (ch & 0xf0) == 0xe0 {
          bytes += 2;
          break;
        } else if (ch & 0xf8) == 0xf0 {
          bytes += 3;
          break;
        } else {
          return Err(FormatError::InvalidSequence);
        }
      }

      let off = self.consumed + bytes;

      if off > self.buffer.len() {
        return Err(FormatError::EndOfFile);
      }

      let mb = &self.buffer[self.consumed..off];

      let Ok(encoded) = str::from_utf8(mb) else {
        return Err(FormatError::InvalidSequence);
      };
      let Some(ch) = encoded.chars().nth(0) else {
        return Err(FormatError::InvalidSequence);
      };

      self.consumed += ch.len_utf8();
      return Ok(ch as u32);
    }

    Err(FormatError::EndOfFile)
  }

  #[inline]
  fn vomit(
    &mut self,
    ch: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.vomit(ch)
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    ch: u8
  ) -> Result<(), FormatError> {
    self.vomit(ch)
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    let Some(encoded_char) = char::from_u32(ch) else {
      return Err(FormatError::InvalidSequence);
    };
    if self.consumed < encoded_char.len_utf8() {
      return Err(FormatError::EndOfFile);
    }
    self.consumed -= encoded_char.len_utf8();
    Ok(())
  }

  #[inline]
  fn get_converted(&self) -> usize {
    self.converted
  }

  #[inline]
  fn increase_converted(&mut self) {
    self.converted += 1;
  }

  #[inline]
  fn get_read(&self) -> usize {
    self.consumed
  }
}
