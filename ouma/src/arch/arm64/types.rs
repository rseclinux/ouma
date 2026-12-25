use crate::types::c_longlong;

pub type c_char = u8;
pub type c_long = i64;
pub type c_ulong = u64;
pub type wchar_t = u32;
pub type int_fast16_t = i64;
pub type int_fast32_t = i64;
pub type uint_fast16_t = u64;
pub type uint_fast32_t = u64;
pub type c_longdouble = f128;

pub(crate) type WrappedLongDouble = crate::support::float::f128::F128;

#[repr(C, align(16))]
pub struct max_align_t {
  _ll: c_longlong,
  _ld: [u8; 16]
}
