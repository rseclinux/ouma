use {
  crate::{
    support::{ffi::va_list::ExtVaList, float::f128::F128},
    types::c_longdouble
  },
  core::ffi::c_void
};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExtVaListInner {
  gpr: i64,
  fpr: i64,
  overflow_arg_area: *const c_void,
  reg_save_area: *const c_void
}

#[inline]
pub unsafe fn get_long_double_value(args: &mut ExtVaList) -> c_longdouble {
  let va = unsafe { args.to_va_list() };
  let result = F128(unsafe { va.next_arg() });
  result
}
