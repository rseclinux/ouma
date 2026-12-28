use {
  super::{Emitter, PChar},
  crate::{
    std::{stdio::FILE, stdlib},
    support::{format::error::FormatError, locale, stdio::IOError}
  },
  core::{ascii::Char, marker::PhantomData}
};

pub(crate) struct FileEmitter<'a, T> {
  file: &'a mut FILE,
  written: usize,
  _phantom: PhantomData<T>
}

impl<'a, T: PChar> FileEmitter<'a, T> {
  #[inline]
  pub const fn new(file: &'a mut FILE) -> Self {
    Self { file, written: 0, _phantom: PhantomData }
  }

  #[inline]
  fn get_written(&self) -> usize {
    self.written
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    match self.file.write(s.as_ptr(), 1, s.len()) {
      | Ok(w) => {
        self.written += w;
        Ok(())
      },
      | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
      | Err(_) => return Err(FormatError::Io)
    }
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[Char]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      match self.file.putc(ch.into()) {
        | Ok(_) => self.written += 1,
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(_) => return Err(FormatError::Io)
      };
    }
    Ok(())
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    for i in s.iter().copied() {
      let ch = i;

      let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
      let len = (ctype.converter.c32tomb)(&mut buffer, ch);
      if len < 0 {
        self.file.set_err();
        return Err(FormatError::InvalidSequence);
      }

      let len = len as usize;
      let p = buffer[..len].as_ptr();

      match self.file.write(p, 1, len) {
        | Ok(w) => {
          self.written += w;
        },
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(_) => return Err(FormatError::Io)
      };
    }

    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(c: char) -> usize {
    c.len_utf8()
  }
}

impl<'a> Emitter for FileEmitter<'a, u8> {
  type FormatChar = u8;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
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
    self.emit_u8_slice(s)
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    self.emit_u32_slice(s)
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_u8_slice(&[c])
  }

  #[inline]
  fn get_unicode_char_len(c: char) -> usize {
    FileEmitter::<Self::FormatChar>::get_unicode_char_len(c)
  }
}

impl<'a> Emitter for FileEmitter<'a, u32> {
  type FormatChar = u32;

  #[inline]
  fn get_written(&self) -> usize {
    self.get_written()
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
    self.emit_u8_slice(s)
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    self.emit_u32_slice(s)
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_u32_slice(&[c])
  }

  #[inline]
  fn get_unicode_char_len(c: char) -> usize {
    FileEmitter::<Self::FormatChar>::get_unicode_char_len(c)
  }
}
