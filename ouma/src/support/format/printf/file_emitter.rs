use {
  super::{Emitter, PChar},
  crate::{
    std::{errno, stdio::FILE, stdlib},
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
    s: &[Char]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      match self.file.putc(ch.into()) {
        | Ok(_) => self.written += 1,
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
        | Err(IOError::Partial(_, e)) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
    }
    Ok(())
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      match self.file.putc(ch) {
        | Ok(_) => self.written += 1,
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
        | Err(IOError::Partial(_, e)) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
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
      let ret = (ctype.converter.c32tomb)(&mut buffer, ch);
      if ret < 0 {
        return Err(FormatError::InvalidSequence);
      }

      if let Err(e) = self.file.putwc(ch) {
        match e {
          | IOError::EndOfFile => return Err(FormatError::EndOfFile),
          | IOError::Errno(e) => return Err(FormatError::Errno(e)),
          | IOError::Partial(_, e) => {
            return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
          }
        };
      }

      self.written += ret as usize;
    }

    Ok(())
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
    c.len_utf8()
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
    s: &[Char]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      match self.file.putwc(ch.into()) {
        | Ok(_) => self.written += 1,
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
        | Err(IOError::Partial(_, e)) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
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

    for i in encoded.chars() {
      let ch = i as u32;

      if let Err(e) = self.file.putwc(ch) {
        match e {
          | IOError::EndOfFile => return Err(FormatError::EndOfFile),
          | IOError::Errno(e) => return Err(FormatError::Errno(e)),
          | IOError::Partial(_, e) => {
            return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
          }
        };
      }

      self.written += 1;
    }

    Ok(())
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for i in s.iter().copied() {
      let ch = i;
      match self.file.putwc(ch) {
        | Ok(_) => self.written += 1,
        | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
        | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
        | Err(IOError::Partial(_, e)) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
    }
    Ok(())
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_u32_slice(&[c])
  }

  #[inline]
  fn get_unicode_char_len(_: char) -> usize {
    1
  }
}
