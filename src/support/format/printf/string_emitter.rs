use {
  super::Emitter,
  crate::{
    std::stdlib,
    support::{format::error::FormatError, locale::ctype::CtypeObject}
  },
  core::{ascii::Char, mem, slice},
  num_traits::ConstZero
};

pub trait PChar: From<Char> + ConstZero + Copy {}
impl<T: From<Char> + ConstZero + Copy> PChar for T {}

#[derive(Debug)]
pub struct BufferedEmitter<'a, T> {
  pub buffer: &'a mut [T],
  written: usize,
  ctype: &'a CtypeObject<'a>
}

impl<'a, T: PChar> BufferedEmitter<'a, T> {
  #[inline]
  pub const fn new(
    buffer: *mut T,
    bufsz: usize,
    ctype: &'a CtypeObject<'a>
  ) -> Self {
    let buffer: &mut [T] = if bufsz == 0 {
      &mut []
    } else {
      unsafe { slice::from_raw_parts_mut(buffer as *mut T, bufsz) }
    };
    Self { buffer, written: 0, ctype }
  }

  #[inline]
  pub fn get_written(&self) -> usize {
    self.written
  }

  #[inline]
  pub fn emit_format_char(
    &mut self,
    ch: T
  ) -> Result<(), FormatError> {
    if self.written + 1 < self.buffer.len() {
      self.buffer[self.written] = ch;
    }
    self.written += 1;
    Ok(())
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[Char]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      if ch == Char::Null {
        return Err(FormatError::BadMatch);
      }
      self.emit_format_char(ch.into())?;
    }
    Ok(())
  }
}

impl<'a> Emitter for BufferedEmitter<'a, u8> {
  type FormatChar = u8;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_format_char(c)
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[core::ascii::Char]
  ) -> Result<(), FormatError> {
    self.emit_ascii_slice(s)
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      self.emit_format_char(ch)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let result = (self.ctype.converter.c32tomb)(&mut buffer, ch);
      if result < 0 {
        return Err(FormatError::InvalidSequence);
      }
      for i in 0..(result as usize) {
        self.emit_format_char(buffer[i])?;
      }
    }
    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(ch: char) -> usize {
    ch.len_utf8()
  }
}

impl<'a> Emitter for BufferedEmitter<'a, u32> {
  type FormatChar = u32;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_format_char(c)
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[core::ascii::Char]
  ) -> Result<(), FormatError> {
    self.emit_ascii_slice(s)
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      self.emit_format_char(ch)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    let Ok(encoded) = str::from_utf8(s) else {
      return Err(FormatError::InvalidSequence);
    };

    for c in encoded.chars() {
      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let ret = (self.ctype.converter.c32tomb)(&mut buffer, c as u32);
      if ret >= 0 {
        self.emit_format_char(c as u32)?;
      } else {
        self.emit_format_char(char::REPLACEMENT_CHARACTER as u32)?;
      }
    }

    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(_: char) -> usize {
    1
  }
}

#[derive(Debug)]
pub struct AllocatedEmitter<'a, T> {
  pub buffer: &'a mut [T],
  written: usize,
  ctype: &'a CtypeObject<'a>
}

impl<'a, T: PChar> AllocatedEmitter<'a, T> {
  #[inline]
  pub fn new(ctype: &'a CtypeObject<'a>) -> Option<Self> {
    let size = 16 / mem::size_of::<T>();
    let p = stdlib::alloc::rs_malloc(size * mem::size_of::<T>());
    if p.is_null() {
      return None;
    }
    let buffer = unsafe { slice::from_raw_parts_mut(p as *mut T, size) };
    Some(Self { buffer, written: 0, ctype })
  }

  #[inline]
  pub fn terminate(&mut self) {
    self.buffer[self.written] = T::ZERO;
  }

  #[inline]
  pub fn get_buffer(&mut self) -> *mut T {
    self.buffer.as_mut_ptr().cast()
  }

  #[inline]
  pub fn get_written(&self) -> usize {
    self.written
  }

  #[inline]
  pub fn emit_format_char(
    &mut self,
    ch: T
  ) -> Result<(), FormatError> {
    if self.written + 1 >= self.buffer.len() {
      let new_len =
        self.buffer.len().checked_mul(2).ok_or(FormatError::Allocation)?;
      let new_bytes = new_len
        .checked_mul(mem::size_of::<T>())
        .ok_or(FormatError::Allocation)?;
      let p =
        stdlib::alloc::rs_realloc(self.buffer.as_mut_ptr().cast(), new_bytes);
      if p.is_null() {
        return Err(FormatError::Allocation);
      }
      self.buffer = unsafe { slice::from_raw_parts_mut(p as *mut T, new_len) };
    }
    self.buffer[self.written] = ch;
    self.written += 1;
    Ok(())
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[Char]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      if ch == Char::Null {
        return Err(FormatError::BadMatch);
      }
      self.emit_format_char(ch.into())?;
    }
    Ok(())
  }
}

impl<'a> Emitter for AllocatedEmitter<'a, u8> {
  type FormatChar = u8;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_format_char(c)
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[core::ascii::Char]
  ) -> Result<(), FormatError> {
    self.emit_ascii_slice(s)
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      self.emit_format_char(ch)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let result = (self.ctype.converter.c32tomb)(&mut buffer, ch);
      if result < 0 {
        return Err(FormatError::InvalidSequence);
      }
      for i in 0..(result as usize) {
        self.emit_format_char(buffer[i])?;
      }
    }
    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(ch: char) -> usize {
    ch.len_utf8()
  }
}

impl<'a> Emitter for AllocatedEmitter<'a, u32> {
  type FormatChar = u32;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_format_char(c)
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[core::ascii::Char]
  ) -> Result<(), FormatError> {
    self.emit_ascii_slice(s)
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for ch in s.iter().copied() {
      self.emit_format_char(ch)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    let Ok(encoded) = str::from_utf8(s) else {
      return Err(FormatError::InvalidSequence);
    };

    for c in encoded.chars() {
      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let ret = (self.ctype.converter.c32tomb)(&mut buffer, c as u32);
      if ret < 0 {
        return Err(FormatError::InvalidSequence);
      }
      self.emit_format_char(c as u32)?;
    }

    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(_: char) -> usize {
    1
  }
}
