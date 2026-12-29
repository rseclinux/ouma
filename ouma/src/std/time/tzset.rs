use {
  crate::{
    std::stdlib::{alloc, env},
    support::sync::Lock,
    types::{c_char, c_int, c_long}
  },
  allocation::{borrow::Cow, ffi::CString},
  core::{cell::SyncUnsafeCell, ffi::CStr, mem, ptr, slice},
  tz::{TimeZoneRef, timezone::TransitionRule},
  tzdb_data::TZ_NAMES
};

#[repr(transparent)]
pub struct TzName(pub [*mut c_char; 2]);
unsafe impl Sync for TzName {}

#[unsafe(no_mangle)]
static rs_daylight: SyncUnsafeCell<c_int> = SyncUnsafeCell::new(0);

#[unsafe(no_mangle)]
static rs_timezone: SyncUnsafeCell<c_long> = SyncUnsafeCell::new(0);

#[unsafe(no_mangle)]
static rs_tzname: SyncUnsafeCell<TzName> =
  SyncUnsafeCell::new(TzName([c"UTC".as_ptr().cast_mut(); 2]));

#[derive(Debug)]
pub(crate) struct TzState<'a> {
  std: Cow<'a, CStr>,
  dst: Cow<'a, CStr>,
  pub timezone: c_long,
  pub daylight: c_int,
  pub tz: TimeZoneRef<'a>
}

impl<'a> TzState<'a> {
  #[inline]
  pub const fn new() -> Self {
    Self {
      std: Cow::Borrowed(c"UTC"),
      dst: Cow::Borrowed(c"UTC"),
      timezone: 0,
      daylight: 0,
      tz: TimeZoneRef::utc()
    }
  }

  #[inline]
  pub fn get_std_str(&self) -> &CStr {
    &self.std
  }

  #[inline]
  pub fn get_dst_str(&self) -> &CStr {
    &self.dst
  }

  #[inline]
  pub fn tzset(&mut self) {
    let tz = env::wrapped_getenv(c"TZ").unwrap_or(c"UTC");

    let tz = if tz.is_empty() { c"UTC" } else { tz };

    if tz.to_bytes().starts_with(&[b'/']) {
      return;
    }

    let tz = tz.to_bytes();

    if let Some(t) = tzdb::tz_by_name(tz) {
      self.tz = t;

      if let Some(rule) = t.extra_rule() {
        match rule {
          | TransitionRule::Alternate(a) => {
            let (s, d) = (a.std(), a.dst());

            let sb = s.time_zone_designation().as_bytes();
            let db = d.time_zone_designation().as_bytes();

            // Rust strings do not contain nul terminators
            let csb = unsafe { CString::from_vec_unchecked(sb.to_vec()) };
            let cdb = unsafe { CString::from_vec_unchecked(db.to_vec()) };

            self.std = Cow::Owned(csb);
            self.dst = Cow::Owned(cdb);

            self.timezone = -(s.ut_offset() as c_long);
            self.daylight = 1;
          },
          | TransitionRule::Fixed(f) => {
            let sb = f.time_zone_designation().as_bytes();

            // Rust strings do not contain nul terminators
            let csb = unsafe { CString::from_vec_unchecked(sb.to_vec()) };

            self.std = Cow::Owned(csb);
            self.dst = Cow::Borrowed(c"");

            self.timezone = -(f.ut_offset() as c_long);
            self.daylight = 0;
          }
        };
      }
    } else {
      self.std = Cow::Borrowed(c"UTC");
      self.dst = Cow::Borrowed(c"UTC");

      self.daylight = 0;
      self.timezone = 0;

      self.tz = TimeZoneRef::utc();
    }

    self.sync_to_global();
  }

  #[inline]
  fn sync_to_global(&self) {
    let std = self.std.as_ref().as_ptr().cast_mut();
    let dst = self.dst.as_ref().as_ptr().cast_mut();

    let tzname_result = TzName([std, dst]);
    unsafe {
      *rs_tzname.get() = tzname_result;
      *rs_timezone.get() = self.timezone;
      *rs_daylight.get() = self.daylight;
    }
  }

  #[inline]
  pub unsafe fn get_timezones() -> *mut *mut c_char {
    let req_len = TZ_NAMES.len() + 1;

    let ptr: *mut *mut c_char =
      alloc::rs_calloc(req_len, mem::size_of::<*mut c_char>()).cast();
    if ptr.is_null() {
      return ptr::null_mut();
    }

    let tz_out = unsafe { slice::from_raw_parts_mut(ptr, req_len) };
    let mut i = 0usize;

    for tz in TZ_NAMES {
      let len = tz.len() + 1;

      let p: *mut u8 = alloc::rs_calloc(len, 1).cast();
      if p.is_null() {
        for j in 0..i {
          alloc::rs_free(tz_out[j].cast());
        }
        alloc::rs_free(ptr.cast());
        return ptr::null_mut();
      }

      let cstr = [tz.as_bytes(), &[0]].concat();

      unsafe { ptr::copy_nonoverlapping(cstr.as_ptr(), p, len) };

      tz_out[i] = p.cast();

      i += 1;
    }

    tz_out[i] = ptr::null_mut();

    ptr
  }
}

pub(crate) static TZ_STATE: Lock<TzState<'static>> = Lock::new(TzState::new());

#[unsafe(no_mangle)]
pub extern "C" fn rs_tzset() {
  let state = &mut TZ_STATE.lock();
  state.tzset();
}
