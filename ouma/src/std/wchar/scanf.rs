use {
  crate::{
    std::{
      errno,
      stdio::{self, FILE, constants, streams}
    },
    support::{
      format::{
        error::FormatError,
        scanf::{self, file_consumer, string_consumer}
      },
      locale
    },
    types::{c_int, wchar_t}
  },
  core::{ffi::VaList, slice, sync::atomic::Ordering}
};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_fwscanf(
  stream: *mut FILE,
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vfwscanf(stream, format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_wscanf(
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vwscanf(format, args)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_swscanf(
  buffer: *const wchar_t,
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vswscanf(buffer, format, args)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vfwscanf(
  stream: *mut FILE,
  format: *const wchar_t,
  mut vlist: VaList
) -> c_int {
  if format.is_null() {
    return stdio::constants::EOF;
  }

  let stream = match unsafe { FILE::from_raw(stream) } {
    | Ok(s) => s,
    | Err(e) => {
      errno::set_errno(e);
      return stdio::constants::EOF;
    }
  };

  let locale = locale::get_thread_locale();
  let format = unsafe {
    slice::from_raw_parts(format as *const u32, super::rs_wcslen(format))
  };

  stream.lock();

  if stream.is_narrow_oriented() {
    stream.set_err();
    stream.unlock();
    errno::set_errno(errno::EILSEQ);
    return stdio::constants::EOF;
  }

  if stream.is_unoriented() {
    stream.wide(1);
  }

  let mut consumer = file_consumer::FileConsumer::<u32>::new(stream);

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
pub extern "C" fn rs_vwscanf(
  format: *const wchar_t,
  vlist: VaList
) -> c_int {
  rs_vfwscanf(streams::rs_stdin.load(Ordering::SeqCst), format, vlist)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vswscanf(
  buffer: *const wchar_t,
  format: *const wchar_t,
  mut vlist: VaList
) -> c_int {
  if buffer.is_null() || format.is_null() {
    return stdio::constants::EOF;
  }

  let locale = locale::get_thread_locale();
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let format = unsafe {
    slice::from_raw_parts(format as *const u32, super::rs_wcslen(format))
  };

  let mut consumer = unsafe {
    string_consumer::StringConsumer::new(
      buffer as *const u32,
      super::rs_wcslen(buffer),
      ctype
    )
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
