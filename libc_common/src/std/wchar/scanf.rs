use {
  crate::{
    std::stdio::constants,
    support::{
      format::{
        error::FormatError,
        scanf::{self, string_consumer::StringConsumer}
      },
      locale
    },
    types::{c_int, wchar_t}
  },
  core::{ffi::VaList, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_vswscanf(
  buffer: *const wchar_t,
  format: *const wchar_t,
  mut vlist: VaList
) -> c_int {
  if buffer.is_null() || format.is_null() {
    return constants::EOF;
  }

  let locale = locale::get_thread_locale();
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let format = unsafe {
    slice::from_raw_parts(format as *const u32, super::rs_wcslen(format))
  };

  let mut consumer = unsafe {
    StringConsumer::new(buffer as *const u32, super::rs_wcslen(buffer), ctype)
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
pub unsafe extern "C" fn rs_swscanf(
  buffer: *const wchar_t,
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vswscanf(buffer, format, args)
}
