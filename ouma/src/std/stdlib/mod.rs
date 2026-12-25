pub mod alloc;
pub mod base64;
pub mod bsearch;
pub mod constants;
pub mod div_abs;
pub mod env;
pub mod multibyte;
pub mod num;
pub mod sort;
pub mod strfromfloat;

use {
  crate::{
    support::locale,
    types::{c_int, size_t}
  },
  core::ffi::c_void
};

pub type comparison_fn_t = extern "C" fn(*const c_void, *const c_void) -> c_int;
pub type comparison_d_fn_t =
  extern "C" fn(*const c_void, *const c_void, *mut c_void) -> c_int;

#[unsafe(no_mangle)]
pub extern "C" fn rs___ctype_get_mb_cur_max() -> size_t {
  let locale = locale::get_thread_locale();
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);
  ctype.converter.mb_cur_max
}
