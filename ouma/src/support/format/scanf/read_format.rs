use {
  super::{Consumer, ScanfArgument, utils::write_signed_integer},
  crate::{support::format::error::FormatError, types::intmax_t}
};

#[inline]
pub fn format_read<C: Consumer>(
  consumer: &mut C,
  ptr: *mut u8,
  arg: &ScanfArgument
) -> Result<(), FormatError> {
  if arg.allocate {
    return Err(FormatError::BadMatch);
  }

  if !arg.suppress {
    let read = consumer.get_read() as intmax_t;

    write_signed_integer(read, ptr, arg)
  } else {
    Ok(())
  }
}
