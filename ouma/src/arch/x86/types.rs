use crate::types::c_longlong;

pub type c_char = i8;
pub type c_long = i32;
pub type c_ulong = u32;
pub type wchar_t = i32;
pub type int_fast16_t = i32;
pub type int_fast32_t = i32;
pub type uint_fast16_t = u32;
pub type uint_fast32_t = u32;
pub type c_longdouble = core::arch::x86::x87_f80;

pub(crate) type WrappedLongDouble = crate::support::float::intel_extended::F80;

#[repr(C, align(16))]
pub struct max_align_t {
  _ll: c_longlong,
  _ld: [u8; 12]
}
