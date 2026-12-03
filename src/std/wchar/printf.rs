use {
  crate::{
    std::{errno, stdlib},
    support::{
      ffi::va_list::ExtVaList,
      format::{
        error::FormatError,
        printf::{
          self,
          string_emitter::{AllocatedEmitter, BufferedEmitter}
        }
      },
      locale
    },
    types::{c_int, size_t, wchar_t}
  },
  core::{ffi::VaList, slice}
};

#[unsafe(no_mangle)]
pub extern "C" fn rs_vswprintf(
  buffer: *mut wchar_t,
  count: size_t,
  format: *const wchar_t,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u32, super::rs_wcslen(format))
  };
  let locale = locale::get_thread_locale();

  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);

  let mut emitter = BufferedEmitter::new(buffer as *mut u32, count, ctype);
  let vlist = unsafe { ExtVaList::from_va_list(vlist) };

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
pub unsafe extern "C" fn rs_swprintf(
  buffer: *mut wchar_t,
  count: size_t,
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vswprintf(buffer, count, format, args)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_vaswprintf(
  strp: *mut *mut wchar_t,
  format: *const wchar_t,
  vlist: VaList
) -> c_int {
  let format = unsafe {
    slice::from_raw_parts(format as *const u32, super::rs_wcslen(format))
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

  let vlist = unsafe { ExtVaList::from_va_list(vlist) };

  let result = printf::inner_printf(&locale, &mut emitter, format, vlist);

  match result {
    | Err(x) => {
      if matches!(x, FormatError::Overflow | FormatError::InvalidSequence) {
        errno::set_errno(x.to_errno());
      }
      let p: *mut u32 = emitter.get_buffer();
      stdlib::alloc::rs_free(p.cast());
      -1
    },
    | Ok(x) => {
      emitter.terminate();
      unsafe { *strp = emitter.get_buffer() as *mut wchar_t };
      x as c_int
    }
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rs_aswprintf(
  strp: *mut *mut wchar_t,
  format: *const wchar_t,
  args: ...
) -> c_int {
  rs_vaswprintf(strp, format, args)
}
