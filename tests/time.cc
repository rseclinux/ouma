#include "common.h"

typedef int64_t rs_time_t;

struct rs_tm
{
  int tm_sec;
  int tm_min;
  int tm_hour;
  int tm_mday;
  int tm_mon;
  int tm_year;
  int tm_wday;
  int tm_yday;
  int tm_isdst;
  long tm_gmtoff;
  const char* tm_zone;
};

struct rs_timespec
{
  rs_time_t tv_sec;
  long tv_nsec;
};

extern "C"
{
  extern int rs_daylight;
  extern long rs_timezone;
  extern char* rs_tzname[];

  char* rs_asctime(const struct rs_tm*);
  char* rs_asctime_r(const struct rs_tm*, char*);
  char* rs_ctime(const rs_time_t*);
  char* rs_ctime_r(const rs_time_t*, char*);
  double rs_difftime(rs_time_t, rs_time_t);
  struct rs_tm* rs_gmtime(const rs_time_t*);
  struct rs_tm* rs_gmtime_r(const rs_time_t*, struct rs_tm*);
  struct rs_tm* rs_localtime(const rs_time_t*);
  struct rs_tm* rs_localtime_r(const rs_time_t*, struct rs_tm*);
  rs_time_t rs_mktime(struct rs_tm*);
  /*
  size_t rs_strftime(char*, size_t, const char*, const struct rs_tm*);
  size_t rs_strftime_l(char*,
                       size_t,
                       const char*,
                       const struct rs_tm*,
                       ouma_locale_t);
  char* rs_strptime(const char*, const char*, struct rs_tm*);
  char* rs_strptime_l(const char* s,
                      const char* format,
                      struct rs_tm* tm,
                      ouma_locale_t locale);
  */
  rs_time_t rs_timegm(struct rs_tm* tm);
  void rs_tzset(void);
}

TEST(tzset, nyc)
{
  rs_setenv("TZ", "America/New_York", 1);

  rs_tzset();

  ASSERT_EQ(rs_timezone, 18000);
  ASSERT_EQ(rs_daylight, 1);
  ASSERT_STREQ("EST", rs_tzname[0]);
  ASSERT_STREQ("EDT", rs_tzname[1]);

  rs_clearenv();
  rs_tzset();

  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);
}

TEST(tzset, moscow)
{
  rs_setenv("TZ", "Europe/Moscow", 1);

  rs_tzset();

  ASSERT_EQ(rs_timezone, -10800);
  ASSERT_EQ(rs_daylight, 0);
  ASSERT_STREQ("MSK", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);

  rs_clearenv();
  rs_tzset();

  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);
}

TEST(tzset, kyiv)
{
  rs_setenv("TZ", "Europe/Kyiv", 1);

  rs_tzset();

  ASSERT_EQ(rs_timezone, -7200);
  ASSERT_EQ(rs_daylight, 1);
  ASSERT_STREQ("EET", rs_tzname[0]);
  ASSERT_STREQ("EEST", rs_tzname[1]);

  rs_clearenv();
  rs_tzset();

  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);
}

enum Month
{
  JANUARY,
  FEBRUARY,
  MARCH,
  APRIL,
  MAY,
  JUNE,
  JULY,
  AUGUST,
  SEPTEMBER,
  OCTOBER,
  NOVEMBER,
  DECEMBER
};

#define tm_year(y) ((y) - 1900)

TEST(timegm, example)
{
  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);

#define EXPECT_TM_EQ(a, b)                                                     \
  do {                                                                         \
    const rs_tm& a_ = (a);                                                     \
    const rs_tm& b_ = (b);                                                     \
    EXPECT_EQ(a_.tm_sec, b_.tm_sec);                                           \
    EXPECT_EQ(a_.tm_min, b_.tm_min);                                           \
    EXPECT_EQ(a_.tm_hour, b_.tm_hour);                                         \
    EXPECT_EQ(a_.tm_mday, b_.tm_mday);                                         \
    EXPECT_EQ(a_.tm_mon, b_.tm_mon);                                           \
    EXPECT_EQ(a_.tm_year, b_.tm_year);                                         \
    EXPECT_EQ(a_.tm_wday, b_.tm_wday);                                         \
    EXPECT_EQ(a_.tm_yday, b_.tm_yday);                                         \
    EXPECT_EQ(a_.tm_isdst, b_.tm_isdst);                                       \
  } while (0)

#define EXPECT_TIMEGM_OK(tm, v)                                                \
  do {                                                                         \
    rs_errno = 0;                                                              \
    rs_time_t r_ = rs_timegm(&(tm));                                           \
    int e_ = rs_errno;                                                         \
    EXPECT_EQ(r_, static_cast<rs_time_t>(v));                                  \
    EXPECT_EQ(e_, 0);                                                          \
  } while (0)

#define EXPECT_TIMEGM_FAILS(tm, err)                                           \
  do {                                                                         \
    rs_errno = 0;                                                              \
    rs_time_t r_ = rs_timegm(&(tm));                                           \
    int e_ = rs_errno;                                                         \
    EXPECT_EQ(r_, static_cast<rs_time_t>(-1));                                 \
    EXPECT_EQ(e_, (err));                                                      \
  } while (0)

  {
    const rs_tm expected{ .tm_sec = 0,
                          .tm_min = 0,
                          .tm_hour = 0,
                          .tm_mday = 1,
                          .tm_mon = Month::JANUARY,
                          .tm_year = tm_year(1970),
                          .tm_wday = 4,
                          .tm_yday = 0,
                          .tm_isdst = 0 };
    rs_tm tm_data = expected;
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, 0);
    EXPECT_TM_EQ(expected, tm_data);
  }

  {
    const rs_tm expected{ .tm_sec = 40,
                          .tm_min = 17,
                          .tm_hour = 20,
                          .tm_mday = 20,
                          .tm_mon = Month::JULY,
                          .tm_year = tm_year(1969),
                          .tm_wday = 0,
                          .tm_yday = 200,
                          .tm_isdst = 0 };
    rs_tm tm_data = expected;
    tm_data.tm_wday = 3;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, -14182940);
    EXPECT_TM_EQ(expected, tm_data);
  }

  {
    const rs_tm expected{ .tm_sec = 0,
                          .tm_min = 0,
                          .tm_hour = 0,
                          .tm_mday = 29,
                          .tm_mon = Month::FEBRUARY,
                          .tm_year = tm_year(2000),
                          .tm_wday = 2,
                          .tm_yday = 59,
                          .tm_isdst = 0 };
    rs_tm tm_data = expected;
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, 951782400);
    EXPECT_TM_EQ(expected, tm_data);
  }

  {
    // 2100 is not a leap year, so February 29th normalizes to March 1st.
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = 0,
                   .tm_hour = 0,
                   .tm_mday = 29,
                   .tm_mon = Month::FEBRUARY,
                   .tm_year = tm_year(2100),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_OK(tm_data, 4107542400);
    EXPECT_TM_EQ((rs_tm{ .tm_sec = 0,
                         .tm_min = 0,
                         .tm_hour = 0,
                         .tm_mday = 1,
                         .tm_mon = Month::MARCH,
                         .tm_year = tm_year(2100),
                         .tm_wday = 1,
                         .tm_yday = 59,
                         .tm_isdst = 0 }),
                 tm_data);
  }

  {
    // Month 12 of 2023 is January 2024.
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = 0,
                   .tm_hour = 0,
                   .tm_mday = 1,
                   .tm_mon = 12,
                   .tm_year = tm_year(2023),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_OK(tm_data, 1704067200);
    EXPECT_TM_EQ((rs_tm{ .tm_sec = 0,
                         .tm_min = 0,
                         .tm_hour = 0,
                         .tm_mday = 1,
                         .tm_mon = Month::JANUARY,
                         .tm_year = tm_year(2024),
                         .tm_wday = 1,
                         .tm_yday = 0,
                         .tm_isdst = 0 }),
                 tm_data);
  }

  {
    // Day 0 of March 2024 is the last day of February 2024.
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = 0,
                   .tm_hour = 0,
                   .tm_mday = 0,
                   .tm_mon = Month::MARCH,
                   .tm_year = tm_year(2024),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_OK(tm_data, 1709164800);
    EXPECT_TM_EQ((rs_tm{ .tm_sec = 0,
                         .tm_min = 0,
                         .tm_hour = 0,
                         .tm_mday = 29,
                         .tm_mon = Month::FEBRUARY,
                         .tm_year = tm_year(2024),
                         .tm_wday = 4,
                         .tm_yday = 59,
                         .tm_isdst = 0 }),
                 tm_data);
  }

  {
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = INT_MAX,
                   .tm_hour = 0,
                   .tm_mday = 1,
                   .tm_mon = Month::JANUARY,
                   .tm_year = tm_year(1970),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_OK(tm_data, 128849018820);
    EXPECT_TM_EQ((rs_tm{ .tm_sec = 0,
                         .tm_min = 7,
                         .tm_hour = 2,
                         .tm_mday = 23,
                         .tm_mon = Month::JANUARY,
                         .tm_year = tm_year(6053),
                         .tm_wday = 4,
                         .tm_yday = 22,
                         .tm_isdst = 0 }),
                 tm_data);
  }

  {
    constexpr rs_time_t INT32_MAX_SECONDS = 2147483647;
    rs_tm expected{ .tm_sec = 7,
                    .tm_min = 14,
                    .tm_hour = 3,
                    .tm_mday = 19,
                    .tm_mon = Month::JANUARY,
                    .tm_year = tm_year(2038),
                    .tm_wday = 2,
                    .tm_yday = 18,
                    .tm_isdst = 0 };
    rs_tm tm_data = expected;
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, INT32_MAX_SECONDS);
    EXPECT_TM_EQ(expected, tm_data);

    // One second later does not fit in 32 bits, but rs_time_t is 64-bit.
    expected.tm_sec = 8;
    tm_data = expected;
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, INT32_MAX_SECONDS + 1);
    EXPECT_TM_EQ(expected, tm_data);
  }

  {
    const rs_tm base{ .tm_sec = 0,
                      .tm_min = 0,
                      .tm_hour = 0,
                      .tm_mday = 1,
                      .tm_mon = Month::JANUARY,
                      .tm_year = tm_year(1970),
                      .tm_wday = 0,
                      .tm_yday = 0,
                      .tm_isdst = 0 };

    rs_tm tm_data = base;
    tm_data.tm_isdst = -1;
    EXPECT_TIMEGM_OK(tm_data, 0);
    EXPECT_EQ(tm_data.tm_isdst, 0);

    tm_data = base;
    tm_data.tm_isdst = 1;
    EXPECT_TIMEGM_OK(tm_data, 0);
    EXPECT_EQ(tm_data.tm_isdst, 0);
  }

  {
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = 0,
                   .tm_hour = 12,
                   .tm_mday = 1,
                   .tm_mon = Month::JUNE,
                   .tm_year = tm_year(2024),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    tm_data.tm_gmtoff = 3600;
    tm_data.tm_zone = nullptr;
    EXPECT_TIMEGM_OK(tm_data, 1717243200);
    EXPECT_EQ(tm_data.tm_gmtoff, 0L);
    EXPECT_STREQ(tm_data.tm_zone, "GMT");
  }

  {
    rs_tm tm_data{ .tm_sec = 0,
                   .tm_min = 0,
                   .tm_hour = 0,
                   .tm_mday = 1,
                   .tm_mon = 12,
                   .tm_year = INT_MAX,
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_FAILS(tm_data, EOVERFLOW);
  }

  {
    rs_tm tm_data{ .tm_sec = 61,
                   .tm_min = -1,
                   .tm_hour = 25,
                   .tm_mday = 0,
                   .tm_mon = -1,
                   .tm_year = tm_year(2024),
                   .tm_wday = 0,
                   .tm_yday = 0,
                   .tm_isdst = 0 };
    EXPECT_TIMEGM_OK(tm_data, 1701392401);
    EXPECT_TM_EQ((rs_tm{ .tm_sec = 1,
                         .tm_min = 0,
                         .tm_hour = 1,
                         .tm_mday = 1,
                         .tm_mon = Month::DECEMBER,
                         .tm_year = tm_year(2023),
                         .tm_wday = 5,
                         .tm_yday = 334,
                         .tm_isdst = 0 }),
                 tm_data);
  }

  {
    const rs_tm expected[] = {
      rs_tm{ .tm_sec = 59,
             .tm_min = 59,
             .tm_hour = 23,
             .tm_mday = 31,
             .tm_mon = Month::DECEMBER,
             .tm_year = tm_year(1969),
             .tm_wday = 3,
             .tm_yday = 364,
             .tm_isdst = 0 },
      rs_tm{ .tm_sec = 15,
             .tm_min = 30,
             .tm_hour = 12,
             .tm_mday = 29,
             .tm_mon = Month::FEBRUARY,
             .tm_year = tm_year(2000),
             .tm_wday = 2,
             .tm_yday = 59,
             .tm_isdst = 0 },
      rs_tm{ .tm_sec = 0,
             .tm_min = 0,
             .tm_hour = 0,
             .tm_mday = 1,
             .tm_mon = Month::MARCH,
             .tm_year = tm_year(1900),
             .tm_wday = 4,
             .tm_yday = 59,
             .tm_isdst = 0 },
    };

    rs_tm tm_data = expected[0];
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, -1);
    EXPECT_TM_EQ(expected[0], tm_data);

    tm_data = expected[1];
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, 951827415);
    EXPECT_TM_EQ(expected[1], tm_data);

    tm_data = expected[2];
    tm_data.tm_wday = 0;
    tm_data.tm_yday = 0;
    EXPECT_TIMEGM_OK(tm_data, -2203891200);
    EXPECT_TM_EQ(expected[2], tm_data);
  }

#undef EXPECT_TM_EQ
#undef EXPECT_TIMEGM_OK
#undef EXPECT_TIMEGM_FAILS
}

TEST(mktime, kyiv)
{
  rs_setenv("TZ", "Europe/Kyiv", 1);

  rs_tzset();

  ASSERT_EQ(rs_timezone, -7200);

  rs_tm tm_data{ .tm_sec = 35,
                 .tm_min = 30,
                 .tm_hour = 19,
                 .tm_mday = 5,
                 .tm_mon = 11,
                 .tm_year = tm_year(2071),
                 .tm_isdst = -1 };

  rs_time_t res = rs_mktime(&tm_data);
  ASSERT_EQ(rs_errno, 0);
  ASSERT_EQ(res, 3216562235);

  rs_clearenv();
  rs_tzset();

  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);
}

TEST(mktime, empty_tz) {
    struct rs_tm t = {};
    t.tm_year = 1980 - 1900;
    t.tm_mon = 6;
    t.tm_mday = 2;

    rs_setenv("TZ", "America/Los_Angeles", 1);
    rs_tzset();
    ASSERT_EQ(static_cast<time_t>(331372800U), rs_mktime(&t));

    t = {};
    t.tm_year = 1980 - 1900;
    t.tm_mon = 6;
    t.tm_mday = 2;

    rs_setenv("TZ", "", 1);
    rs_tzset();
    ASSERT_EQ(static_cast<time_t>(331344000U), rs_mktime(&t));

    rs_clearenv();
}
