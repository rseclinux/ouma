//
// libxcrypt api is trully a G-d forsaken abomination I HAVE EVER
// SEEN in my life.
// it was made by retards like Solar Designer (see crypt_blowfish),
// musl author and some fucks at Red Hat/SUSE who decided to write libxcrypt,
// despite original glibc's crypt was doing RIGHT thing. The most hilarious
// thing is that those guys decided to return "*" or "*0" or "*1"
// garbage that has led to *sshole. Seriosly, shall I move rsec to OpenBSD
// or XNU kernel? Linux is doomed since it's creation and not associating with
// them would do a favor to me. Anyways, HAIL GNU!
//

use {
  crate::{
    std::{errno, stdlib::alloc},
    types::{c_char, c_int}
  },
  core::{
    cell::SyncUnsafeCell,
    ffi::{CStr, c_void},
    mem,
    ptr
  },
  zeroize::Zeroize
};

pub mod argon2;
pub mod base64;
pub mod pbkdf2;
pub mod sha;
pub mod yescrypt;

const FORBIDDEN_SALT_CHARS: &[char] =
  &['*', '!', ',', ':', ';', '\\', ' ', '\n', '\r'];

pub const CRYPT_MAX_PASSPHASE_SIZE: usize = 256;

pub const CRYPT_OUTPUT_SIZE: usize = 256;
pub const CRYPT_GENSALT_OUTPUT_SIZE: usize = 192;

struct HashingScheme {
  pub name: &'static [u8],
  pub func:
    for<'a> fn(&[u8], &[u8], &'a mut [u8]) -> Result<&'a mut [u8], c_int>
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Zeroize)]
pub struct crypt_data {
  pub output: [u8; CRYPT_OUTPUT_SIZE],
  pub setting: [u8; CRYPT_GENSALT_OUTPUT_SIZE],
  pub initialized: c_char
}

impl crypt_data {
  #[inline]
  pub const fn new() -> Self {
    Self {
      output: [0u8; CRYPT_OUTPUT_SIZE],
      setting: [0u8; CRYPT_GENSALT_OUTPUT_SIZE],
      initialized: 0
    }
  }
}

const SCHEMES: [HashingScheme; 9] = [
  HashingScheme { name: b"$5$", func: sha::sha256crypt_rn },
  HashingScheme { name: b"$6$", func: sha::sha512crypt_rn },
  HashingScheme {
    name: b"$pbkdf2-sha256$",
    func: pbkdf2::pbkdf2sha256crypt_rn
  },
  HashingScheme {
    name: b"$pbkdf2-sha512$",
    func: pbkdf2::pbkdf2sha512crypt_rn
  },
  HashingScheme { name: b"$argon2$", func: argon2::argon2crypt_rn },
  HashingScheme { name: b"$argon2d$", func: argon2::argon2dcrypt_rn },
  HashingScheme { name: b"$argon2i$", func: argon2::argon2icrypt_rn },
  HashingScheme { name: b"$argon2id$", func: argon2::argon2idcrypt_rn },
  HashingScheme { name: b"$y$", func: yescrypt::yescrypt_rn }
];

#[thread_local]
static CRYPT_GLOBAL: SyncUnsafeCell<crypt_data> =
  SyncUnsafeCell::new(crypt_data::new());

#[unsafe(no_mangle)]
pub extern "C" fn rs_crypt(
  phrase: *const c_char,
  setting: *const c_char
) -> *mut c_char {
  rs_crypt_r(phrase, setting, CRYPT_GLOBAL.get())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_crypt_r(
  phrase: *const c_char,
  setting: *const c_char,
  data: *mut crypt_data
) -> *mut c_char {
  if phrase.is_null() || setting.is_null() || data.is_null() {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let phrase = unsafe { CStr::from_ptr(phrase).to_bytes() };
  let setting = unsafe { CStr::from_ptr(setting).to_bytes() };

  let cd = unsafe { &mut *data };

  cd.output.zeroize();
  cd.setting.zeroize();

  let result = SCHEMES
    .iter()
    .find(|s| setting.starts_with(s.name))
    .map(|s| (s.func)(&phrase, &setting, cd.output.as_mut_slice()));

  match result {
    | Some(Ok(r)) => r.as_mut_ptr().cast(),
    | Some(Err(e)) => {
      errno::set_errno(e);
      ptr::null_mut()
    },
    | None => {
      errno::set_errno(errno::ENOSYS);
      ptr::null_mut()
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_crypt_ra(
  phrase: *const c_char,
  setting: *const c_char,
  data: *mut *mut c_void,
  size: *mut c_int
) -> *mut c_char {
  if phrase.is_null() || setting.is_null() || data.is_null() || size.is_null() {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let p: *mut crypt_data;
  let mut allocated = false;

  if unsafe { !(*data).is_null() } {
    if unsafe { *size != mem::size_of::<crypt_data>() as c_int } {
      errno::set_errno(errno::EINVAL);
      return ptr::null_mut();
    }

    p = unsafe { (*data).cast() };
  } else {
    if unsafe { *size != 0 } {
      errno::set_errno(errno::EINVAL);
      return ptr::null_mut();
    }

    p = alloc::rs_calloc(1, mem::size_of::<crypt_data>()).cast();
    if p.is_null() {
      errno::set_errno(errno::ENOMEM);
      return ptr::null_mut();
    }

    allocated = true;
  }

  let result = rs_crypt_rn(
    phrase,
    setting,
    p.cast(),
    mem::size_of::<crypt_data>() as c_int
  );
  if result.is_null() {
    if allocated {
      alloc::rs_free(p.cast());
    }
    return ptr::null_mut();
  }

  if allocated {
    unsafe {
      *data = p.cast();
      *size = (mem::size_of::<crypt_data>()) as c_int;
    }
  }

  result
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_crypt_rn(
  phrase: *const c_char,
  setting: *const c_char,
  data: *mut c_void,
  size: c_int
) -> *mut c_char {
  if size < 0 {
    errno::set_errno(errno::ERANGE);
    return ptr::null_mut();
  }

  if data.is_null() || phrase.is_null() || setting.is_null() {
    errno::set_errno(errno::EINVAL);
    return ptr::null_mut();
  }

  let size = size as usize;

  if size < mem::size_of::<crypt_data>() {
    errno::set_errno(errno::ERANGE);
    return ptr::null_mut();
  }

  let phrase = unsafe { CStr::from_ptr(phrase).to_bytes() };
  let setting = unsafe { CStr::from_ptr(setting).to_bytes() };

  let cd = unsafe { &mut *(data as *mut crypt_data) };

  cd.output.zeroize();
  cd.setting.zeroize();

  let result = SCHEMES
    .iter()
    .find(|s| setting.starts_with(s.name))
    .map(|s| (s.func)(&phrase, &setting, cd.output.as_mut_slice()));

  match result {
    | Some(Ok(r)) => r.as_mut_ptr().cast(),
    | Some(Err(e)) => {
      errno::set_errno(e);
      ptr::null_mut()
    },
    | None => {
      errno::set_errno(errno::ENOSYS);
      ptr::null_mut()
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_crypt_preferred_method() -> *const c_char {
  c"$argon2id$".as_ptr()
}
