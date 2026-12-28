use {
  crate::{
    std::{errno, stdio::FILE, stdlib, string},
    support::{
      format::{
        error::FormatError,
        printf::{
          self,
          Emitter,
          file_emitter::FileEmitter,
          string_emitter::{AllocatedEmitter, BufferedEmitter}
        }
      },
      locale
    },
    types::{c_char, c_int, size_t}
  },
  core::{ffi::VaList, slice, sync::atomic::Ordering}
};

#[derive(Debug)]
struct UnboundedEmitter<'a> {
  ptr: *mut u8,
  written: usize,
  ctype: &'a locale::ctype::CtypeObject<'a>
}

impl<'a> UnboundedEmitter<'a> {
  #[inline]
  pub const fn new(
    ptr: *mut c_char,
    ctype: &'a locale::ctype::CtypeObject
  ) -> Self {
    Self { ptr: ptr as *mut u8, written: 0, ctype }
  }

  #[inline]
  pub unsafe fn terminate(&mut self) {
    unsafe { *self.ptr.offset(self.written as isize) = b'\0' };
  }

  #[inline]
  pub fn emit_u8(
    &mut self,
    ch: u8
  ) -> Result<(), FormatError> {
    if !self.ptr.is_null() {
      unsafe { *self.ptr.offset(self.written as isize) = ch };
    }
    self.written += 1;
    Ok(())
  }

  #[inline]
  pub fn emit_u32(
    &mut self,
    ch: u32
  ) -> Result<(), FormatError> {
    let mut buffer = [0u8; stdlib::constants::MB_LEN_MAX];
    let result = (self.ctype.converter.c32tomb)(&mut buffer, ch);
    if result < 0 {
      self.emit_u8(b'?')?;
      return Ok(());
    }
    for i in 0..(result as usize) {
      self.emit_u8(buffer[i])?;
    }
    Ok(())
  }
}

impl<'a> Emitter for UnboundedEmitter<'a> {
  type FormatChar = u8;

  #[inline]
  fn get_written(&self) -> usize {
    self.written
  }

  #[inline]
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError> {
    self.emit_u8(c)
  }

  #[inline]
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError> {
    for i in s {
      self.emit_u8(*i)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_ascii_slice(
    &mut self,
    s: &[core::ascii::Char]
  ) -> Result<(), FormatError> {
    for i in s {
      self.emit_u8(*i as u8)?;
    }
    Ok(())
  }

  #[inline]
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError> {
    for i in s {
      self.emit_u32(*i)?;
    }
    Ok(())
  }

  #[inline]
  fn get_unicode_char_len(c: char) -> usize {
    c.len_utf8()
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_asprintf(
  strp: *mut *mut c_char,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vasprintf(strp, format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_fprintf(
  stream: *mut FILE,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vfprintf(stream, format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_printf(
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vprintf(format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_snprintf(
  buffer: *mut c_char,
  count: size_t,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vsnprintf(buffer, count, format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_sprintf(
  buffer: *mut c_char,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vsprintf(buffer, format, args)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vasprintf(
  strp: *mut *mut c_char,
  format: *const c_char,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };
  let locale = locale::get_thread_locale();

  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let emitter = AllocatedEmitter::new(ctype);
  let mut emitter = match emitter {
    | Some(e) => e,
    | None => {
      errno::set_errno(errno::ENOMEM);
      return -1;
    }
  };

  let result = printf::inner_printf(&locale, &mut emitter, format, vlist);

  match result {
    | Err(x) => {
      if matches!(x, FormatError::Overflow | FormatError::InvalidSequence) {
        errno::set_errno(x.to_errno());
      }
      let p: *mut u8 = emitter.get_buffer();
      stdlib::alloc::rs_free(p.cast());
      -1
    },
    | Ok(x) => {
      emitter.terminate();
      unsafe { *strp = emitter.get_buffer() as *mut c_char };
      x as c_int
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vfprintf(
  stream: *mut FILE,
  format: *const c_char,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return -1;
    }
  };

  let locale = locale::get_thread_locale();

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();
    errno::set_errno(errno::EILSEQ);
    return -1;
  }

  if stream.is_unoriented() {
    stream.wide(-1);
  }

  let mut emitter = FileEmitter::<u8>::new(stream);

  let result = printf::inner_printf(locale, &mut emitter, format, vlist);

  stream.unlock();

  match result {
    | Err(x) => {
      if !matches!(x, FormatError::BadMatch | FormatError::EndOfFile) {
        errno::set_errno(x.to_errno());
      }
      -1
    },
    | Ok(x) => x as c_int
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vprintf(
  format: *const c_char,
  vlist: VaList
) -> c_int {
  rs_vfprintf(super::streams::rs_stdout.load(Ordering::SeqCst), format, vlist)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vsnprintf(
  buffer: *mut c_char,
  count: size_t,
  format: *const c_char,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };
  let locale = locale::get_thread_locale();

  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let mut emitter = BufferedEmitter::new(buffer as *mut u8, count, ctype);

  let result = printf::inner_printf(&locale, &mut emitter, format, vlist);

  if count > 0 {
    let written = emitter.get_written();
    let terminate = if written < count - 1 { written } else { count - 1 };
    emitter.buffer[terminate] = 0;
  }

  match result {
    | Err(x) => {
      if matches!(x, FormatError::Overflow | FormatError::InvalidSequence) {
        errno::set_errno(x.to_errno());
      }
      -1
    },
    | Ok(x) => x as c_int
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vsprintf(
  buffer: *mut c_char,
  format: *const c_char,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };
  let locale = locale::get_thread_locale();

  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let mut emitter = UnboundedEmitter::new(buffer, ctype);

  let result = printf::inner_printf(&locale, &mut emitter, format, vlist);

  unsafe { emitter.terminate() };

  match result {
    | Err(x) => {
      if matches!(x, FormatError::Overflow | FormatError::InvalidSequence) {
        errno::set_errno(x.to_errno());
      }
      -1
    },
    | Ok(x) => x as c_int
  }
}
