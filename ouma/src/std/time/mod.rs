// Inverse date algorithm from Ben Joffe, "The Julian Map" (Nov 2025).
// https://www.benjoffe.com/fast-date#inverse
//
// Code taken from LLVM libc
//

use {
  crate::{
    std::errno,
    support::string::cbuf::CBufWriter,
    types::{c_char, c_double, c_int, c_long, time_t}
  },
  core::{cell::SyncUnsafeCell, fmt::Write, ptr, slice},
  tz::timezone::TransitionRule
};

pub mod tzset;

const SHIFT_BASE: time_t = 14700;
const YEAR_SHIFT: time_t = SHIFT_BASE * 400;
const RATA_SHIFT: time_t = 719468 + 146097 * SHIFT_BASE + 1;

const CUMULATIVE_DAYS_BEFORE_MONTH: &[i32] =
  &[0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

// ERAS: number of 400-year eras to shift into the future; chosen to
// maximize the symmetric range around the Unix epoch in 64-bit.
const ERAS: i64 = 4726498270;
// D_SHIFT: reversed day count from the epoch alignment point 0000-02-29.
// 146097 = days per 400-year era; 719469 = days from 0000-02-29 to
// 1970-01-01 (one day earlier than the 719468 used by forward algorithms).
const D_SHIFT: i64 = 146097 * ERAS - 719469;
// Y_SHIFT: converts reversed year count back to a forward year.
const Y_SHIFT: i64 = 400 * ERAS - 1;
// C1-C3: fixed-point reciprocals for multiply-shift division.
// The >>64 bit-shift is "free" on 64-bit CPUs (just reads the high
// register of the 128-bit multiplication result).
const C1: u64 = 505054698555331; // floor(2^64 * 4 / 146097)
const C2: u64 = 50504432782230121; // ceil(2^64 * 4 / 1461)
const C3: u64 = 8619973866219416; // floor(2^64 / 2140)

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct tm {
  pub tm_sec: c_int,
  pub tm_min: c_int,
  pub tm_hour: c_int,
  pub tm_mday: c_int,
  pub tm_mon: c_int,
  pub tm_year: c_int,
  pub tm_wday: c_int,
  pub tm_yday: c_int,
  pub tm_is_dst: c_int,
  pub tm_gmtoff: c_long,
  pub tm_zone: *const c_char
}

unsafe impl Sync for tm {}

impl tm {
  #[inline]
  pub const fn new() -> Self {
    Self {
      tm_sec: 0,
      tm_min: 0,
      tm_hour: 0,
      tm_mday: 0,
      tm_mon: 0,
      tm_year: 0,
      tm_wday: 0,
      tm_yday: 0,
      tm_is_dst: 0,
      tm_gmtoff: 0,
      tm_zone: ptr::null()
    }
  }
}

#[derive(Debug, Clone, Copy)]
struct TimeOfDay {
  pub hour: i32,
  pub minute: i32,
  pub second: i32
}

impl TimeOfDay {
  const H_MUL: u64 = ((1 << 32) / 3600) + 1;
  const M_MUL: u64 = ((1 << 32) / 60) + 1;

  #[inline]
  pub fn new(seconds: u32) -> Self {
    let h = u64::from(seconds) * Self::H_MUL;
    let m = h as u32;
    let s = (u64::from(seconds) * Self::M_MUL) as u32;

    let hour: i32 = (h >> 32) as i32;
    let minute: i32 = ((u64::from(m) * 60) >> 32) as i32;
    let second: i32 = ((u64::from(s) * 60) >> 32) as i32;

    Self { hour, minute, second }
  }
}

#[inline]
fn is_valid_timestamp(timestamp: time_t) -> bool {
  // Serenity OS Note: these correspond to the number of seconds from epoch to
  // the dates "Jan 1 00:00:00 -2147483648" and "Dec 31 23:59:59 2147483647",
  // respectively, which are the smallest and biggest representable dates without overflowing tm->tm_year,
  // if it is an int.
  const SMALLEST: time_t = -67768040609740800;
  const BIGGEST: time_t = 67768036191676799;
  (SMALLEST..=BIGGEST).contains(&timestamp)
}

#[inline]
fn get_weekday(days: i64) -> i32 {
  const M: u64 = (u64::MAX / 7) + 1;
  const Z: u64 = 0x9492 << 48;
  let days = days as u64;
  ((days.wrapping_mul(M).wrapping_add(Z)) >> 61) as i32
}

#[inline]
fn is_leap_year(year: i64) -> bool {
  year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[inline]
fn update_from_seconds(
  seconds: time_t,
  tm: &mut tm
) -> Result<(), c_int> {
  if !is_valid_timestamp(seconds) {
    return Err(errno::EOVERFLOW);
  }

  let mut days = seconds / 86400;
  let mut remaining_seconds = seconds % 86400;
  if remaining_seconds < 0 {
    remaining_seconds += 86400;
    days -= 1;
  }

  let unix_days = days;

  let rev = D_SHIFT - unix_days;
  let cen = (((rev as u128) * u128::from(C1)) >> 64u128) as i64;
  let jul = rev + cen - (cen / 4);

  let num = (jul as u128) * u128::from(C2);
  let yrs = Y_SHIFT - (num >> 64) as i64;
  let low = (num) as u64;

  let ypt = ((u128::from(low) * 782432u128) >> 64) as u64;

  let bump = ypt < 126464;
  let shift: i64 = if bump { 191360 } else { 977792 };

  let n_val: i64 = (yrs & 3) * 512 + shift - (ypt as i64);
  let d_val: i64 =
    ((u128::from(n_val.cast_unsigned() & 65535) * u128::from(C3)) >> 64) as i64;

  let d: i32 = (d_val + 1) as i32;
  let m: i32 = (n_val >> 16) as i32;
  let year_full: i64 = yrs + i64::from(bump);

  let tm_year =
    i32::try_from(year_full - 1900).map_err(|_| errno::EOVERFLOW)?;

  debug_assert!((1..=12).contains(&m));

  let is_leap = is_leap_year(year_full);
  let mut yday = CUMULATIVE_DAYS_BEFORE_MONTH[(m) as usize] + d - 1;
  if is_leap && m > 2 {
    yday += 1;
  }

  let wday = get_weekday(unix_days);

  tm.tm_year = tm_year;
  tm.tm_mon = m - 1;
  tm.tm_mday = d;
  tm.tm_wday = wday;
  tm.tm_yday = yday;

  let tod = TimeOfDay::new(remaining_seconds as u32);

  tm.tm_hour = tod.hour;
  tm.tm_min = tod.minute;
  tm.tm_sec = tod.second;

  Ok(())
}

#[inline]
fn inner_localtime<'a>(
  timer: time_t,
  result: &mut tm,
  s: Option<&tzset::TzState<'a>>
) -> Result<(), c_int> {
  let new = tzset::TzState::new();
  let state = s.unwrap_or(&new);
  let tz = state.tz;
  let is_gmtime = s.is_none();
  let mut timer = timer;

  if is_gmtime {
    result.tm_gmtoff = 0;
    result.tm_zone = c"UTC".as_ptr();
    result.tm_is_dst = 0;
  } else {
    let lt = tz.find_local_time_type(timer).map_err(|_| errno::EOVERFLOW)?;
    let off = lt.ut_offset();
    timer = timer.checked_add(time_t::from(off)).ok_or(errno::EOVERFLOW)?;
    result.tm_gmtoff = c_long::from(off);
    result.tm_is_dst = lt.is_dst() as c_int;
    result.tm_zone = if lt.is_dst() {
      state.get_dst_str().as_ptr()
    } else {
      state.get_std_str().as_ptr()
    };
  }

  update_from_seconds(timer, result)?;

  Ok(())
}

#[inline]
fn inner_mktime<'a>(
  tm: &mut tm,
  s: Option<&tzset::TzState<'a>>
) -> Result<time_t, c_int> {
  let new = tzset::TzState::new();
  let state = s.unwrap_or(&new);
  let tz = state.tz;

  let total_months = time_t::from(tm.tm_mon);
  let mut year = time_t::from(tm.tm_year) + 1900;
  let mut month = total_months % 12;
  year += total_months / 12;
  if month < 0 {
    month += 12;
    year -= 1;
  }
  month += 1;

  let day = time_t::from(tm.tm_mday);

  let bump = month <= 2;
  let y = year + YEAR_SHIFT - time_t::from(bump);
  let cent = y.div_euclid(100);
  let phase = if bump { 8829 } else { -2919 };

  let y_days = y * 365 + y.div_euclid(4) - cent + cent.div_euclid(4);
  let m_days = (979 * month + phase) / 32;
  let total_days = y_days + m_days + day - RATA_SHIFT;

  let mut seconds: time_t = time_t::from(tm.tm_sec) +
    time_t::from(tm.tm_min) * 60 +
    time_t::from(tm.tm_hour) * 3600 +
    total_days * 86400;

  if !is_valid_timestamp(seconds) {
    return Err(errno::EOVERFLOW);
  }

  // timegm case
  if s.is_none() {
    tm.tm_gmtoff = 0;
    tm.tm_zone = c"GMT".as_ptr();
    tm.tm_is_dst = 0;

    update_from_seconds(seconds, tm)?;

    return Ok(seconds);
  }

  let local = tz.find_local_time_type(seconds).map_err(|_| errno::EOVERFLOW)?;
  let local = tz
    .find_local_time_type(seconds - time_t::from(local.ut_offset()))
    .map_err(|_| errno::EOVERFLOW)?;

  let (std, dst) = if let Some(rule) = tz.extra_rule() {
    match rule {
      | TransitionRule::Alternate(a) => (a.std(), Some(a.dst())),
      | TransitionRule::Fixed(f) => (f, None)
    }
  } else {
    (local, None)
  };

  let (offset, is_dst) = if tm.tm_is_dst < 0 {
    (local.ut_offset(), local.is_dst())
  } else if let Some(d) = dst &&
    tm.tm_is_dst > 0
  {
    (d.ut_offset(), true)
  } else {
    (std.ut_offset(), false)
  };

  seconds =
    seconds.checked_sub(time_t::from(offset)).ok_or(errno::EOVERFLOW)?;
  tm.tm_is_dst = is_dst as c_int;

  tm.tm_zone = if is_dst {
    state.get_dst_str().as_ptr()
  } else {
    state.get_std_str().as_ptr()
  };

  tm.tm_gmtoff = c_long::from(offset);

  update_from_seconds(seconds, tm)?;

  Ok(seconds)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_asctime(tmp: *const tm) -> *mut c_char {
  static BUF: SyncUnsafeCell<[u8; 26]> = SyncUnsafeCell::new([0; 26]);
  let buf = unsafe { &mut *BUF.get() };
  rs_asctime_r(tmp, buf.as_mut_ptr().cast())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_asctime_r(
  tmp: *const tm,
  buf: *mut c_char
) -> *mut c_char {
  const WDAY_NAME: [&str; 7] =
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
  const MON_NAME: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
    "Nov", "Dec"
  ];

  if tmp.is_null() || buf.is_null() {
    return ptr::null_mut();
  }

  let tm = unsafe { &*tmp };
  let buf = unsafe { slice::from_raw_parts_mut(buf as *mut u8, 26) };

  let mut writer = CBufWriter::new(buf);

  let Some(y) = tm.tm_year.checked_add(1900) else {
    return ptr::null_mut();
  };

  let Some(wday) = WDAY_NAME.get(tm.tm_wday as usize).copied() else {
    return ptr::null_mut();
  };
  let Some(mon) = MON_NAME.get(tm.tm_mon as usize).copied() else {
    return ptr::null_mut();
  };

  if write!(
    &mut writer,
    "{:.3} {:.3}{:3} {:02}:{:02}:{:02} {}\n\0",
    wday, mon, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec, y
  )
  .is_err()
  {
    return ptr::null_mut();
  }

  let w = writer.get_written();

  let r = &mut buf[..w];

  r.as_mut_ptr().cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ctime(timep: *const time_t) -> *mut c_char {
  static BUF: SyncUnsafeCell<[u8; 26]> = SyncUnsafeCell::new([0; 26]);
  let buf = unsafe { &mut *BUF.get() };
  rs_ctime_r(timep, buf.as_mut_ptr().cast())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_ctime_r(
  timep: *const time_t,
  buf: *mut c_char
) -> *mut c_char {
  let mut tm = tm::new();
  if rs_localtime_r(timep, &mut tm).is_null() {
    return ptr::null_mut();
  }
  rs_asctime_r(&tm, buf)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_difftime(
  t1: time_t,
  t2: time_t
) -> c_double {
  (t1 - t2) as c_double
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_gmtime(timer: *const time_t) -> *mut tm {
  static BUF: SyncUnsafeCell<tm> = SyncUnsafeCell::new(tm::new());
  rs_gmtime_r(timer, BUF.get())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_gmtime_r(
  timer: *const time_t,
  buf: *mut tm
) -> *mut tm {
  if timer.is_null() || buf.is_null() {
    return ptr::null_mut();
  }

  let timer = unsafe { *timer };
  let result = unsafe { &mut *buf };

  if let Err(e) = inner_localtime(timer, result, None) {
    errno::set_errno(e);
    return ptr::null_mut();
  };

  buf
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_localtime(timer: *const time_t) -> *mut tm {
  static BUF: SyncUnsafeCell<tm> = SyncUnsafeCell::new(tm::new());
  rs_localtime_r(timer, BUF.get())
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_localtime_r(
  timer: *const time_t,
  buf: *mut tm
) -> *mut tm {
  if timer.is_null() || buf.is_null() {
    return ptr::null_mut();
  }

  let timer = unsafe { *timer };
  let result = unsafe { &mut *buf };

  let state = &mut tzset::TZ_STATE.lock();
  state.tzset();

  if let Err(e) = inner_localtime(timer, result, Some(state)) {
    errno::set_errno(e);
    return ptr::null_mut();
  };

  buf
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_timegm(arg: *mut tm) -> time_t {
  if arg.is_null() {
    return -1;
  }

  let arg = unsafe { &mut *arg };

  match inner_mktime(arg, None) {
    | Ok(sec) => sec,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mktime(arg: *mut tm) -> time_t {
  if arg.is_null() {
    return -1;
  }

  let arg = unsafe { &mut *arg };

  let state = &mut tzset::TZ_STATE.lock();
  state.tzset();

  match inner_mktime(arg, Some(state)) {
    | Ok(sec) => sec,
    | Err(e) => {
      errno::set_errno(e);
      -1
    }
  }
}
