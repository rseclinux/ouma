use {
  super::alloc,
  crate::{
    std::errno,
    support::sync::Lock,
    types::{c_char, c_int}
  },
  allocation::collections::{BTreeMap, btree_map},
  allocator_api2::{SliceExt, vec::Vec},
  core::{
    ffi::CStr,
    mem,
    ptr,
    slice,
    sync::atomic::{AtomicPtr, Ordering}
  }
};

#[unsafe(no_mangle)]
pub static rs_environ: AtomicPtr<*mut c_char> = AtomicPtr::new(ptr::null_mut());

#[inline]
fn environ_get() -> *mut *mut c_char {
  rs_environ.load(Ordering::SeqCst)
}

#[inline]
fn environ_set(val: *mut *mut c_char) {
  rs_environ.store(val, Ordering::SeqCst);
}

#[inline]
fn allocate_env_cstr<'a>(
  key: &[u8],
  value: &[u8]
) -> Result<*mut c_char, c_int> {
  if key.is_empty() || value.is_empty() {
    return Err(errno::ENOMEM);
  }

  let len = key.len() + 1 + value.len();

  let ptr: *mut c_char = alloc::rs_calloc(len, mem::size_of::<c_char>()).cast();
  if ptr.is_null() {
    return Err(errno::ENOMEM);
  }

  Ok(ptr)
}

#[inline]
fn try_vec_push<T: Copy>(
  something: T,
  out: &mut Vec<T>
) -> Result<(), c_int> {
  out.push_within_capacity(something).map_err(|_| errno::ENOMEM)?;

  Ok(())
}

#[inline]
fn try_vec_extend_from_slice<T: Copy>(
  slice: &[T],
  out: &mut Vec<T>
) -> Result<(), c_int> {
  if out.try_reserve_exact(slice.len()).is_err() {
    return Err(errno::ENOMEM);
  }

  out.extend_from_slice(slice);

  Ok(())
}

#[derive(Debug)]
struct EnvironManager {
  pub is_global_allocated: bool,
  envs: BTreeMap<Vec<u8>, Vec<u8>>,
  environ_storage: Vec<(bool, *mut c_char)>,
  environ: *mut *mut c_char
}

unsafe impl Send for EnvironManager {}

impl EnvironManager {
  #[inline]
  pub const fn new() -> Self {
    Self {
      is_global_allocated: false,
      envs: BTreeMap::new(),
      environ_storage: Vec::new(),
      environ: ptr::null_mut()
    }
  }

  #[inline]
  fn get_environ_size(e: *mut *mut c_char) -> usize {
    if e.is_null() {
      return 0;
    }

    let mut i = 0usize;

    while unsafe { !(*e.add(i)).is_null() } {
      i += 1;
    }

    i
  }

  #[inline]
  fn clear_manager(&mut self) {
    let old_environ = self.environ;

    for &(owned, q) in self.environ_storage.iter() {
      if owned {
        alloc::rs_free(q.cast());
      }
    }

    if !old_environ.is_null() {
      alloc::rs_free(old_environ.cast());
    }

    self.environ_storage.clear();
    self.environ = ptr::null_mut();
    self.envs.clear();
    self.is_global_allocated = false;
  }

  #[inline]
  fn sync_from_global(&mut self) -> Result<(), c_int> {
    let environ_ptr = environ_get();
    let environ_size = Self::get_environ_size(environ_ptr);

    let environ_slice: &[*mut c_char] = if environ_size == 0 {
      &[]
    } else {
      unsafe { slice::from_raw_parts(environ_ptr, environ_size) }
    };

    let mut new_envs: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();

    let mut new_storage: Vec<(bool, *mut c_char)> = Vec::new();
    if new_storage.try_reserve_exact(environ_size + 1).is_err() {
      return Err(errno::ENOMEM);
    }

    for &p in environ_slice {
      let cstr = unsafe { CStr::from_ptr(p).to_bytes_with_nul() };

      let mut split = cstr.splitn(2, |&ch| ch == b'=');
      let (Some(key), Some(value)) = (split.next(), split.next()) else {
        continue;
      };

      let key = Vec::try_from(key).map_err(|_| errno::ENOMEM)?;
      let value = Vec::try_from(value).map_err(|_| errno::ENOMEM)?;

      new_envs.insert(key, value);

      let owned = self.environ_storage.iter().any(|&(o, q)| o && q == p);

      try_vec_push((owned, p), &mut new_storage)?;
    }

    try_vec_push((false, ptr::null_mut()), &mut new_storage)?;

    for &(o, q) in self.environ_storage.iter() {
      if o && !new_storage.iter().any(|&(_, p)| p == q) {
        alloc::rs_free(q.cast());
      }
    }

    let ours = !environ_ptr.is_null() && environ_ptr == self.environ;
    if !ours && !self.environ.is_null() {
      alloc::rs_free(self.environ.cast());
    }
    self.environ = if ours { environ_ptr } else { ptr::null_mut() };

    self.environ_storage = new_storage;
    self.envs = new_envs;
    self.is_global_allocated = false;

    Ok(())
  }

  #[inline]
  fn sync_to_global(
    &mut self,
    need_realloc: bool
  ) -> Result<(), c_int> {
    let environ_ptr = environ_get();

    if !need_realloc && !self.environ.is_null() && self.environ == environ_ptr {
      let len = self.environ_storage.len();
      let environ_slice =
        unsafe { slice::from_raw_parts_mut(environ_ptr, len) };

      debug_assert!(self.environ_storage.len() == environ_slice.len());

      for (dst, src) in environ_slice.iter_mut().zip(&self.environ_storage) {
        *dst = src.1;
      }

      return Ok(());
    }

    let n = self.envs.len() + 1;

    let new_environ: *mut *mut c_char =
      alloc::rs_calloc(n, mem::size_of::<*mut c_char>()).cast();
    if new_environ.is_null() {
      return Err(errno::ENOMEM);
    }

    let mut new_storage: Vec<(bool, *mut c_char)> = Vec::new();
    if new_storage.try_reserve_exact(n).is_err() {
      alloc::rs_free(new_environ.cast());
      return Err(errno::ENOMEM);
    }

    let new_environ_slice =
      unsafe { slice::from_raw_parts_mut(new_environ, n) };

    let mut i = 0usize;
    for (k, v) in self.envs.iter() {
      if k.ends_with(&[b'\0']) {
        continue;
      }
      if !v.ends_with(&[b'\0']) {
        continue;
      }

      let klen = k.len();
      let vlen = v.len();

      let cstrp = match allocate_env_cstr(k, v) {
        | Ok(p) => p,
        | Err(e) => {
          for &(owned, q) in new_storage.iter() {
            if owned {
              alloc::rs_free(q.cast());
            }
          }
          alloc::rs_free(new_environ.cast());
          return Err(e);
        }
      };

      let cstr =
        unsafe { slice::from_raw_parts_mut(cstrp as *mut u8, klen + 1 + vlen) };

      cstr[..klen].copy_from_slice(k);
      cstr[klen] = b'=';
      cstr[klen + 1..].copy_from_slice(v);

      new_environ_slice[i] = cstrp;
      try_vec_push((true, cstrp), &mut new_storage)?;

      i += 1;
    }

    new_environ_slice[i] = ptr::null_mut();
    try_vec_push((false, ptr::null_mut()), &mut new_storage)?;

    environ_set(new_environ);

    let old_environ = self.environ;

    for &(owned, q) in self.environ_storage.iter() {
      if owned {
        alloc::rs_free(q.cast());
      }
    }

    if !old_environ.is_null() {
      alloc::rs_free(old_environ.cast());
    }

    self.environ_storage = new_storage;
    self.environ = new_environ;
    self.is_global_allocated = true;

    Ok(())
  }

  #[inline]
  fn is_synced(&self) -> bool {
    let environ_ptr = environ_get();
    let esz = Self::get_environ_size(environ_ptr);

    if esz + 1 != self.environ_storage.len() {
      return false;
    }

    if esz == 0 {
      return true;
    }

    let e = unsafe { slice::from_raw_parts(environ_ptr, esz) };

    e.iter().zip(&self.environ_storage).all(|(&f, &(_, s))| f == s)
  }

  #[inline]
  fn inner_putenv(
    &mut self,
    string: &[u8],
    overwrite: bool
  ) -> Result<(), c_int> {
    if !string.ends_with(&[b'\0']) {
      return Err(errno::EINVAL);
    }

    let mut needs_realloc = false;

    if !self.is_synced() {
      self.sync_from_global()?;
      needs_realloc = true;
    }

    let mut split = string.splitn(2, |&ch| ch == b'=');
    let (Some(key), Some(value)) = (split.next(), split.next()) else {
      return Err(errno::EINVAL);
    };

    if key.is_empty() {
      return Err(errno::EINVAL);
    }

    let key = Vec::try_from(key).map_err(|_| errno::ENOMEM)?;
    let value = Vec::try_from(value).map_err(|_| errno::ENOMEM)?;

    match self.envs.entry(key) {
      | btree_map::Entry::Occupied(mut e) => {
        if !overwrite {
          return Ok(());
        }
        e.insert(value);
      },
      | btree_map::Entry::Vacant(e) => {
        needs_realloc = true;
        e.insert(value);
      }
    }

    self.sync_to_global(needs_realloc)?;
    Ok(())
  }

  #[inline]
  pub fn putenv(
    &mut self,
    string: &CStr
  ) -> Result<(), c_int> {
    self.inner_putenv(string.to_bytes_with_nul(), true)
  }

  #[inline]
  pub fn setenv(
    &mut self,
    key: &CStr,
    value: &CStr,
    overwrite: bool
  ) -> Result<(), c_int> {
    let key = key.to_bytes();
    let value = value.to_bytes_with_nul();

    if key.is_empty() || key.iter().any(|&c| c == b'=') {
      return Err(errno::EINVAL);
    }

    let len = key.len() + 1 + value.len();

    let mut out = Vec::with_capacity(len);
    try_vec_extend_from_slice(key, &mut out)?;
    try_vec_push(b'=', &mut out)?;
    try_vec_extend_from_slice(value, &mut out)?;

    self.inner_putenv(out.as_slice(), overwrite)
  }

  #[inline]
  pub fn unsetenv(
    &mut self,
    name: &CStr
  ) -> Result<(), c_int> {
    let name = name.to_bytes();

    if name.is_empty() || name.iter().any(|&c| c == b'=') {
      return Err(errno::EINVAL);
    }

    let mut needs_realloc = false;

    if !self.is_synced() {
      self.sync_from_global()?;
      needs_realloc = true;
    }

    if self.envs.remove(&name.to_vec2()).is_none() {
      return Ok(());
    }

    self.sync_to_global(needs_realloc)?;

    Ok(())
  }

  #[inline]
  pub fn clearenv(&mut self) -> c_int {
    self.clear_manager();
    environ_set(ptr::null_mut());
    0
  }

  #[inline]
  pub fn getenv<'a>(
    &mut self,
    name: &CStr
  ) -> Option<&'a mut [u8]> {
    let name = name.to_bytes();

    if name.is_empty() || name.iter().any(|&c| c == b'=') {
      return None;
    }

    if !self.is_synced() {
      self.sync_from_global().ok()?;
    }

    let Some(result) = self.envs.get_mut(&name.to_vec2()) else {
      return None;
    };

    Some(unsafe {
      slice::from_raw_parts_mut(result.as_mut_ptr(), result.len())
    })
  }
}

static ENVIRON: Lock<EnvironManager> = Lock::new(EnvironManager::new());

#[unsafe(no_mangle)]
pub extern "C" fn rs_clearenv() -> c_int {
  let guard = &mut *ENVIRON.lock();
  guard.clearenv()
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_getenv(name: *const c_char) -> *mut c_char {
  if name.is_null() {
    return ptr::null_mut();
  }

  let name = unsafe { CStr::from_ptr(name) };

  let guard = &mut *ENVIRON.lock();
  let result = guard.getenv(name);

  result.map(|r| r.as_mut_ptr().cast()).unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_putenv(string: *mut c_char) -> c_int {
  if string.is_null() {
    errno::set_errno(errno::EINVAL);
    return -1;
  }

  let string = unsafe { CStr::from_ptr(string) };

  let guard = &mut *ENVIRON.lock();
  let result = guard.putenv(string);

  match result {
    | Ok(_) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_setenv(
  name: *const c_char,
  value: *const c_char,
  overwrite: c_int
) -> c_int {
  if name.is_null() || value.is_null() {
    errno::set_errno(errno::EINVAL);
    return -1;
  }

  let name = unsafe { CStr::from_ptr(name) };
  let value = unsafe { CStr::from_ptr(value) };
  let overwrite: bool = if overwrite == 0 { false } else { true };

  let guard = &mut *ENVIRON.lock();
  let result = guard.setenv(name, value, overwrite);

  match result {
    | Ok(_) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_unsetenv(name: *const c_char) -> c_int {
  if name.is_null() {
    errno::set_errno(errno::EINVAL);
    return -1;
  }

  let name = unsafe { CStr::from_ptr(name) };

  let guard = &mut *ENVIRON.lock();
  let result = guard.unsetenv(name);

  match result {
    | Ok(_) => 0,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

// TODO: secure_getenv

#[inline]
pub(crate) fn wrapped_getenv<'a>(name: &CStr) -> Option<&'a CStr> {
  let ptr = rs_getenv(name.as_ptr());
  if ptr.is_null() { None } else { Some(unsafe { CStr::from_ptr(ptr) }) }
}
