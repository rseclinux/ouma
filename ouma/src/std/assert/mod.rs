use {
  crate::{
    std::stdio,
    types::{c_char, c_uint}
  },
  core::{process, sync::atomic::Ordering}
};

#[unsafe(no_mangle)]
extern "C" fn rs___assert_fail(
  assertion: *const c_char,
  file: *const c_char,
  line: c_uint,
  function: *const c_char
) {
  unsafe {
    stdio::printf::rs_fprintf(
      stdio::streams::rs_stderr.load(Ordering::SeqCst),
      c"%s:%u: %s%sAssertion `%s' failed.\n".as_ptr(),
      file,
      line,
      if function.is_null() { c"".as_ptr() } else { function },
      if function.is_null() { c"".as_ptr() } else { c": ".as_ptr() },
      assertion
    );
  }
  process::crash();
}
