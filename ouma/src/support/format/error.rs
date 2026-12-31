use crate::std::errno;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FormatError {
  InvalidSequence,
  InvalidArg,
  Allocation,
  BadMatch,
  BadFileDesc,
  EndOfFile,
  Overflow,
  Errno(i32)
}

impl FormatError {
  #[inline]
  pub fn set_errno(self) {
    match self {
      | Self::BadMatch | Self::EndOfFile => {},
      | Self::Allocation => errno::set_errno(errno::ENOMEM),
      | Self::InvalidArg => errno::set_errno(errno::EINVAL),
      | Self::InvalidSequence => errno::set_errno(errno::EILSEQ),
      | Self::BadFileDesc => errno::set_errno(errno::EBADF),
      | Self::Overflow => errno::set_errno(errno::EOVERFLOW),
      | Self::Errno(e) => errno::set_errno(e)
    };
  }
}
