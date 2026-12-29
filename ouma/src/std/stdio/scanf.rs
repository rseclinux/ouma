use {
  super::{FILE, streams},
  crate::{
    std::{errno, stdio::constants, string},
    support::{
      format::{
        error::FormatError,
        scanf::{self, file_consumer, string_consumer::StringConsumer}
      },
      locale
    },
    types::{c_char, c_int}
  },
  core::{ffi::VaList, slice, sync::atomic::Ordering}
};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_fscanf(
  stream: *mut FILE,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vfscanf(stream, format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_scanf(
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vscanf(format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_sscanf(
  buffer: *const c_char,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vsscanf(buffer, format, args)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vfscanf(
  stream: *mut FILE,
  format: *const c_char,
  mut vlist: VaList
) -> c_int {
  if format.is_null() {
    return super::constants::EOF;
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return super::constants::EOF;
    }
  };

  let locale = locale::get_thread_locale();
  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };

  stream.lock();

  if stream.is_wide_oriented() {
    stream.set_err();
    stream.unlock();
    errno::set_errno(errno::EILSEQ);
    return super::constants::EOF;
  }

  if stream.is_unoriented() {
    stream.wide(-1);
  }

  let mut consumer = file_consumer::FileConsumer::<u8>::new(stream);

  let result = scanf::inner_scanf(&locale, &mut consumer, format, &mut vlist);

  let converted = consumer.get_converted();

  stream.unlock();

  match result {
    | Ok(_) => converted as c_int,
    | Err(e) => match e {
      | FormatError::EndOfFile if converted == 0 => constants::EOF,
      | _ => converted as c_int
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vscanf(
  format: *const c_char,
  vlist: VaList
) -> c_int {
  rs_vfscanf(streams::rs_stdin.load(Ordering::SeqCst), format, vlist)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vsscanf(
  buffer: *const c_char,
  format: *const c_char,
  mut vlist: VaList
) -> c_int {
  if buffer.is_null() || format.is_null() {
    return super::constants::EOF;
  }

  let locale = locale::get_thread_locale();
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let format = unsafe {
    slice::from_raw_parts(format as *const u8, string::rs_strlen(format))
  };

  let mut consumer = unsafe {
    StringConsumer::new(buffer as *const u8, string::rs_strlen(buffer), ctype)
  };

  let result = scanf::inner_scanf(&locale, &mut consumer, format, &mut vlist);

  match result {
    | Ok(_) => consumer.get_converted() as c_int,
    | Err(e) => match e {
      | FormatError::EndOfFile if consumer.get_converted() == 0 => {
        constants::EOF
      },
      | _ => consumer.get_converted() as c_int
    }
  }
}
