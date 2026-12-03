use {
  crate::{
    std::{stdio::constants, string},
    support::{
      format::{
        error::FormatError,
        scanf::{self, string_consumer::StringConsumer}
      },
      locale
    },
    types::{c_char, c_int}
  },
  core::{ffi::VaList, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_vsscanf(
  buffer: *const c_char,
  format: *const c_char,
  mut vlist: VaList
) -> c_int {
  if buffer.is_null() || format.is_null() {
    return constants::EOF;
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_sscanf(
  buffer: *const c_char,
  format: *const c_char,
  args: ...
) -> c_int {
  rs_vsscanf(buffer, format, args)
}
