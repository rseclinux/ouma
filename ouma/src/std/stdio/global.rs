use {
  super::FILE,
  core::{ptr, sync::atomic::AtomicPtr}
};

#[unsafe(no_mangle)]
pub static rs_stdin: AtomicPtr<FILE> = AtomicPtr::new(ptr::null_mut());

#[unsafe(no_mangle)]
pub static rs_stdout: AtomicPtr<FILE> = AtomicPtr::new(ptr::null_mut());

#[unsafe(no_mangle)]
pub static rs_stderr: AtomicPtr<FILE> = AtomicPtr::new(ptr::null_mut());
