use {
  super::{Consumer, SChar},
  crate::{
    std::{stdio::FILE, stdlib},
    support::{format::error::FormatError, locale, stdio::IOError}
  },
  core::{marker::PhantomData, mem}
};

pub(crate) struct FileConsumer<'a, T> {
  file: &'a mut FILE,
  converted: usize,
  consumed: usize,
  _phantom: PhantomData<T>
}

impl<'a, T: SChar> FileConsumer<'a, T> {
  #[inline]
  pub const fn new(file: &'a mut FILE) -> Self {
    Self { file, converted: 0, consumed: 0, _phantom: PhantomData }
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

  #[inline]
  fn consume_u8(&mut self) -> Result<u8, FormatError> {
    match self.file.getc() {
      | Ok(ch) => {
        self.consumed += 1;
        Ok(ch)
      },
      | Err(IOError::EndOfFile) => Err(FormatError::EndOfFile),
      | Err(_) => Err(FormatError::Io)
    }
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    ch: u8
  ) -> Result<(), FormatError> {
    debug_assert!(self.consumed > 0);
    debug_assert!(self.file.error() == 0 && self.file.eof() == 0);

    let ch = ch as i32;

    if let Err(e) = self.file.ungetc(ch) {
      match e {
        | IOError::EndOfFile => return Err(FormatError::EndOfFile),
        | _ => return Err(FormatError::Io)
      };
    };

    self.consumed -= 1;

    Ok(())
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    let ch = match self.file.getwc() {
      | Ok(ch) => ch,
      | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
      | Err(_) => return Err(FormatError::Io)
    };

    if mem::size_of::<T>() == mem::size_of::<u8>() {
      let locale = locale::get_thread_locale();
      get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let result = (ctype.converter.c32tomb)(&mut buffer, ch);
      if result < 0 &&
        !char::from_u32(ch)
          .and_then(|c| Some(c.is_whitespace()))
          .unwrap_or(false)
      {
        return Err(FormatError::InvalidSequence);
      }

      self.consumed += result as usize;
    } else {
      self.consumed += 1;
    }

    Ok(ch)
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    debug_assert!(self.consumed > 0);
    debug_assert!(self.file.error() == 0 && self.file.eof() == 0);

    if let Err(e) = self.file.ungetwc(ch) {
      match e {
        | IOError::EndOfFile => return Err(FormatError::EndOfFile),
        | _ => return Err(FormatError::Io)
      };
    };

    if mem::size_of::<T>() == mem::size_of::<u8>() {
      let locale = locale::get_thread_locale();
      get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let result = (ctype.converter.c32tomb)(&mut buffer, ch);
      if result < 0 {
        return Err(FormatError::InvalidSequence);
      }

      let result = result as usize;

      debug_assert!(self.consumed.checked_sub(result).is_some());

      self.consumed -= result;
    } else {
      self.consumed -= 1;
    }

    Ok(())
  }
}

impl<'a> Consumer for FileConsumer<'a, u8> {
  type FormatChar = u8;

  #[inline]
  fn consume(&mut self) -> Result<Self::FormatChar, FormatError> {
    self.consume_u8()
  }

  #[inline]
  fn vomit(
    &mut self,
    ch: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.vomit_u8(ch)
  }

  #[inline]
  fn consume_u8(&mut self) -> Result<u8, FormatError> {
    self.consume_u8()
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    ch: u8
  ) -> Result<(), FormatError> {
    self.vomit_u8(ch)
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    self.consume_u32()
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    self.vomit_u32(ch)
  }

  #[inline]
  fn get_read(&self) -> usize {
    self.get_read()
  }

  #[inline]
  fn get_converted(&self) -> usize {
    self.get_converted()
  }

  #[inline]
  fn increase_converted(&mut self) {
    self.increase_converted();
  }
}

impl<'a> Consumer for FileConsumer<'a, u32> {
  type FormatChar = u32;

  #[inline]
  fn consume(&mut self) -> Result<Self::FormatChar, FormatError> {
    self.consume_u32()
  }

  #[inline]
  fn vomit(
    &mut self,
    ch: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.vomit_u32(ch)
  }

  #[inline]
  fn consume_u8(&mut self) -> Result<u8, FormatError> {
    self.consume_u8()
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    ch: u8
  ) -> Result<(), FormatError> {
    self.vomit_u8(ch)
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    self.consume_u32()
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    self.vomit_u32(ch)
  }

  #[inline]
  fn get_read(&self) -> usize {
    self.get_read()
  }

  #[inline]
  fn get_converted(&self) -> usize {
    self.get_converted()
  }

  #[inline]
  fn increase_converted(&mut self) {
    self.increase_converted();
  }
}
