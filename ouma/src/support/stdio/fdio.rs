use super::{FileInner, SeekWhence};

pub(crate) struct FDIO(pub i32);

// TODO: someday we will have syscalls!
impl FileInner for FDIO {
  #[inline]
  fn read_impl(
    &mut self,
    _buf: &mut [u8]
  ) -> Result<usize, i32> {
    todo!()
  }

  #[inline]
  fn write_impl(
    &mut self,
    _buf: &[u8]
  ) -> Result<usize, i32> {
    todo!()
  }

  #[inline]
  fn seek_impl(
    &mut self,
    _offset: crate::types::off_t,
    _whence: SeekWhence
  ) -> Result<crate::types::off_t, i32> {
    todo!()
  }

  #[inline]
  fn close_impl(&mut self) -> Result<(), i32> {
    todo!()
  }

  #[inline]
  fn get_fd(&self) -> Result<i32, i32> {
    todo!()
  }
}
