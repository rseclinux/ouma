use {
  crate::{std::errno, support::stdio::FileHandle, types::c_int},
  allocator_api2::boxed::Box,
  core::ptr
};

pub mod constants;
pub mod printf;
pub mod scanf;

#[repr(C)]
pub struct FILE {
  pub inner: *mut FileHandle
}

impl FILE {
  #[inline]
  pub unsafe fn from_raw<'a>(
    p: *mut Self
  ) -> Result<&'a mut FileHandle, c_int> {
    if p.is_null() {
      return Err(errno::EBADF);
    }

    let derefed = unsafe { &*p };

    if derefed.inner.is_null() {
      return Err(errno::EBADF);
    }

    Ok(unsafe { &mut *derefed.inner })
  }

  #[inline]
  pub unsafe fn from_raw_boxed(p: *mut Self) -> Result<Box<FileHandle>, c_int> {
    if p.is_null() {
      return Err(errno::EBADF);
    }

    let derefed = unsafe { Box::from_raw(p) };

    if derefed.inner.is_null() {
      return Err(errno::EBADF);
    }

    Ok(unsafe { Box::from_raw(derefed.inner) })
  }

  #[inline]
  pub fn into_raw(boxxy: Box<FileHandle>) -> *mut Self {
    let inner = Box::into_raw(boxxy);

    let Ok(ba) = Box::try_new(Self { inner }) else {
      errno::set_errno(errno::ENOMEM);
      return ptr::null_mut();
    };

    Box::into_raw(ba)
  }
}
