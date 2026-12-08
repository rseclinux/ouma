use {
  crate::{
    allocation::borrow::ToOwned,
    std::errno,
    support::locale::{LocaleObject, is_posix_locale},
    types::c_int
  },
  allocation::borrow::Cow,
  core::ffi,
  smallvec::SmallVec
};

const DAYS: [Cow<'static, ffi::CStr>; 7] = [
  Cow::Borrowed(c"Sunday"),
  Cow::Borrowed(c"Monday"),
  Cow::Borrowed(c"Tuesday"),
  Cow::Borrowed(c"Wednesday"),
  Cow::Borrowed(c"Thursday"),
  Cow::Borrowed(c"Friday"),
  Cow::Borrowed(c"Saturday")
];

const DAYS_ABBR: [Cow<'static, ffi::CStr>; 7] = [
  Cow::Borrowed(c"Sun"),
  Cow::Borrowed(c"Mon"),
  Cow::Borrowed(c"Tue"),
  Cow::Borrowed(c"Wed"),
  Cow::Borrowed(c"Thu"),
  Cow::Borrowed(c"Fri"),
  Cow::Borrowed(c"Sat")
];

const MONTHS: [Cow<'static, ffi::CStr>; 12] = [
  Cow::Borrowed(c"January"),
  Cow::Borrowed(c"February"),
  Cow::Borrowed(c"March"),
  Cow::Borrowed(c"April"),
  Cow::Borrowed(c"May"),
  Cow::Borrowed(c"June"),
  Cow::Borrowed(c"July"),
  Cow::Borrowed(c"August"),
  Cow::Borrowed(c"September"),
  Cow::Borrowed(c"October"),
  Cow::Borrowed(c"November"),
  Cow::Borrowed(c"December")
];

const MONTHS_ABBR: [Cow<'static, ffi::CStr>; 12] = [
  Cow::Borrowed(c"Jan"),
  Cow::Borrowed(c"Feb"),
  Cow::Borrowed(c"Mar"),
  Cow::Borrowed(c"Apr"),
  Cow::Borrowed(c"May"),
  Cow::Borrowed(c"Jun"),
  Cow::Borrowed(c"Jul"),
  Cow::Borrowed(c"Aug"),
  Cow::Borrowed(c"Sep"),
  Cow::Borrowed(c"Oct"),
  Cow::Borrowed(c"Nov"),
  Cow::Borrowed(c"Dec")
];

#[derive(Debug)]
pub struct TimeObject<'a> {
  name: Cow<'a, ffi::CStr>,
  pub am_str: Cow<'a, ffi::CStr>,
  pub pm_str: Cow<'a, ffi::CStr>,
  pub days: SmallVec<[Cow<'static, ffi::CStr>; 7]>,
  pub days_abbr: SmallVec<[Cow<'static, ffi::CStr>; 7]>,
  pub months: SmallVec<[Cow<'static, ffi::CStr>; 12]>,
  pub months_abbr: SmallVec<[Cow<'static, ffi::CStr>; 12]>,
  pub alt_months: SmallVec<[Cow<'static, ffi::CStr>; 12]>,
  pub alt_months_abbr: SmallVec<[Cow<'static, ffi::CStr>; 12]>,
  pub alternative_digits: SmallVec<[Cow<'static, ffi::CStr>; 99]>,
  pub time_fmt: Cow<'a, ffi::CStr>,
  pub time_fmt_am_pm: Cow<'a, ffi::CStr>,
  pub date_fmt: Cow<'a, ffi::CStr>,
  pub date_time_fmt: Cow<'a, ffi::CStr>
}

impl<'a> TimeObject<'a> {
  #[inline]
  pub const fn new() -> TimeObject<'a> {
    Self {
      name: Cow::Borrowed(c"C"),
      am_str: Cow::Borrowed(c"AM"),
      pm_str: Cow::Borrowed(c"PM"),
      days: SmallVec::from_const(DAYS),
      days_abbr: SmallVec::from_const(DAYS_ABBR),
      months: SmallVec::from_const(MONTHS),
      months_abbr: SmallVec::from_const(MONTHS_ABBR),
      alt_months: SmallVec::new_const(),
      alt_months_abbr: SmallVec::new_const(),
      alternative_digits: SmallVec::new_const(),
      time_fmt: Cow::Borrowed(c"%H:%M:%S"),
      time_fmt_am_pm: Cow::Borrowed(c"%I:%M:%S %p"),
      date_fmt: Cow::Borrowed(c"%m/%d/%y"),
      date_time_fmt: Cow::Borrowed(c"%a %b %e %H:%M:%S %Y")
    }
  }
}

impl<'a> LocaleObject for TimeObject<'a> {
  #[inline]
  fn setlocale(
    &mut self,
    locale: &ffi::CStr
  ) -> Result<&ffi::CStr, c_int> {
    let name = locale.to_str().map_err(|_| errno::EINVAL)?;

    if is_posix_locale(name) {
      return Ok(self.set_to_posix(locale));
    }

    Err(errno::ENOENT)
  }

  #[inline]
  fn set_to_posix(
    &mut self,
    locale: &ffi::CStr
  ) -> &ffi::CStr {
    *self = Self::new();

    self.name = Cow::Owned(locale.to_owned());
    self.name.as_ref()
  }

  #[inline]
  fn get_name(&self) -> &ffi::CStr {
    self.name.as_ref()
  }
}

impl<'a> Default for TimeObject<'a> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
