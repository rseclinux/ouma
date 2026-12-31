use {
  super::{Consumer, SChar},
  crate::{
    std::{errno, stdio::FILE, stdlib},
    support::{format::error::FormatError, locale, stdio::IOError},
    types::mbstate_t
  },
  core::marker::PhantomData
};

pub(crate) struct FileConsumer<'a, T> {
  file: &'a mut FILE,
  converted: usize,
  consumed: usize,
  multibyte: [u8; stdlib::constants::MB_LEN_MAX],
  pending: usize,
  pending_len: usize,
  _phantom: PhantomData<T>
}

impl<'a, T: SChar> FileConsumer<'a, T> {
  #[inline]
  pub const fn new(file: &'a mut FILE) -> Self {
    Self {
      file,
      converted: 0,
      consumed: 0,
      multibyte: [0u8; stdlib::constants::MB_LEN_MAX],
      pending: 0,
      pending_len: 0,
      _phantom: PhantomData
    }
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
    match self.file.getc() {
      | Ok(ch) => {
        self.consumed += 1;
        Ok(ch)
      },
      | Err(IOError::EndOfFile) => Err(FormatError::EndOfFile),
      | Err(IOError::Errno(e)) => Err(FormatError::Errno(e)),
      | Err(IOError::Partial(_, e)) => {
        Err(FormatError::Errno(e.unwrap_or(errno::EIO)))
      }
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
        | IOError::Errno(e) => return Err(FormatError::Errno(e)),
        | IOError::Partial(_, e) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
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
      | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
      | Err(IOError::Partial(_, e)) => {
        return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
      }
    };

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
    let ret = (ctype.converter.c32tomb)(&mut buffer, ch);
    if ret < 0 {
      // since getwc already consumed the char
      self.consumed += 1;
      return Err(FormatError::InvalidSequence);
    }

    self.consumed += ret as usize;

    Ok(ch)
  }

  #[inline]
  fn vomit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    debug_assert!(self.file.error() == 0 && self.file.eof() == 0);

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
    let ret = (ctype.converter.c32tomb)(&mut buffer, ch);
    if ret < 0 {
      return Err(FormatError::InvalidSequence);
    }

    let ret = ret as usize;
    debug_assert!(self.consumed >= ret);

    if let Err(e) = self.file.ungetwc(ch) {
      match e {
        | IOError::EndOfFile => return Err(FormatError::EndOfFile),
        | IOError::Errno(e) => return Err(FormatError::Errno(e)),
        | IOError::Partial(_, e) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
    };

    self.consumed -= ret;

    Ok(())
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
    if self.pending < self.pending_len {
      let b = self.multibyte[self.pending];

      if self.pending == 0 {
        self.consumed += 1;
      }

      self.pending += 1;
      return Ok(b);
    }

    let ch = match self.file.getwc() {
      | Ok(ch) => ch,
      | Err(IOError::EndOfFile) => return Err(FormatError::EndOfFile),
      | Err(IOError::Errno(e)) => return Err(FormatError::Errno(e)),
      | Err(IOError::Partial(_, e)) => {
        return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
      }
    };

    self.consumed += 1;

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let len = (ctype.converter.c32tomb)(&mut self.multibyte, ch);
    if len < 0 {
      self.pending = 0;
      self.pending_len = 0;
      return Err(FormatError::InvalidSequence);
    }

    self.pending_len = len as usize;
    self.pending = 1;

    Ok(self.multibyte[0])
  }

  #[inline]
  fn vomit_u8(
    &mut self,
    _ch: u8
  ) -> Result<(), FormatError> {
    debug_assert!(self.consumed > 0);

    if self.pending > 0 {
      self.pending -= 1;

      if self.pending == 0 {
        self.consumed -= 1;
      }

      return Ok(());
    }

    if self.pending_len == 0 {
      return Err(FormatError::BadMatch);
    }

    let locale = locale::get_thread_locale();
    get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

    let save = self.pending_len;
    self.pending_len = 0;

    let mut ps = mbstate_t::new();
    let mut ch = 0u32;
    let ret =
      (ctype.converter.mbtoc32)(&mut ch, &self.multibyte[..save], &mut ps);
    if ret < 0 {
      return Err(FormatError::InvalidSequence);
    }

    if let Err(e) = self.file.ungetwc(ch) {
      match e {
        | IOError::EndOfFile => return Err(FormatError::EndOfFile),
        | IOError::Errno(e) => return Err(FormatError::Errno(e)),
        | IOError::Partial(_, e) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
    };

    Ok(())
  }

  #[inline]
  fn consume_u32(&mut self) -> Result<u32, FormatError> {
    match self.file.getwc() {
      | Ok(ch) => {
        self.consumed += 1;
        Ok(ch)
      },
      | Err(IOError::EndOfFile) => Err(FormatError::EndOfFile),
      | Err(IOError::Errno(e)) => Err(FormatError::Errno(e)),
      | Err(IOError::Partial(_, e)) => {
        Err(FormatError::Errno(e.unwrap_or(errno::EIO)))
      }
    }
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
        | IOError::Errno(e) => return Err(FormatError::Errno(e)),
        | IOError::Partial(_, e) => {
          return Err(FormatError::Errno(e.unwrap_or(errno::EIO)));
        }
      };
    };

    self.consumed -= 1;

    Ok(())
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
