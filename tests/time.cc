#include "common.h"
#include <cstdlib>
#include <ctime>
#include <gtest/gtest.h>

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

TEST(asctime, euromaidan)
{
  rs_tm t = { .tm_mday = 21, .tm_mon = 10, .tm_year = 2013 - 1900 };
  ASSERT_NE(rs_asctime(&t), nullptr);
  ASSERT_STREQ("Sun Nov 21 00:00:00 2013\n", rs_asctime(&t));
}

TEST(asctime_r, euromaidan)
{
  char buf[26];

  rs_tm t = { .tm_mday = 22, .tm_mon = 01, .tm_year = 2014 - 1900 };
  ASSERT_NE(rs_asctime_r(&t, buf), nullptr);
  ASSERT_STREQ("Sun Feb 22 00:00:00 2014\n", rs_asctime_r(&t, buf));
}

TEST(ctime, euromaidan)
{
  rs_time_t gem = 1384992000;

  rs_setenv("TZ", "Europe/Kyiv", 1);

  ASSERT_NE(rs_ctime(&gem), nullptr);
  ASSERT_STREQ(rs_ctime(&gem), "Thu Nov 21 02:00:00 2013\n");

  rs_clearenv();
}

TEST(ctime_r, euromaidan)
{
  char buf[26];
  rs_time_t gem = 1393027200;

  rs_setenv("TZ", "Europe/Kyiv", 1);

  ASSERT_NE(rs_ctime_r(&gem, buf), nullptr);
  ASSERT_STREQ(rs_ctime_r(&gem, buf), "Sat Feb 22 02:00:00 2014\n");

  rs_clearenv();
}

TEST(difftime, examples)
{
  ASSERT_EQ(2000, rs_difftime(1000, -1000));
  ASSERT_EQ(-2000, rs_difftime(-1000, 1000));

  ASSERT_EQ(-2, rs_difftime(1414143811, 1414143813));
  ASSERT_EQ(-1, rs_difftime(1414143812, 1414143813));
  ASSERT_EQ(0, rs_difftime(1414143813, 1414143813));
  ASSERT_EQ(1, rs_difftime(1414143814, 1414143813));
  ASSERT_EQ(2, rs_difftime(1414143815, 1414143813));
}

TEST(gmtime, key_years)
{
  struct TestCase
  {
    rs_time_t timestamp;
    int year;
    int wday;
    const char* description;
  };

  TestCase cases[] = {
    { -62198755200LL, -1, 5, "-0001-01-01 (before year zero)" },
    { -62167219200LL, 0, 6, "0000-01-01 (leap year zero)" },
    { -2208988800, 1900, 1, "1900-01-01 Monday (non-leap century)" },
    { 0, 1970, 4, "1970-01-01 Thursday (epoch)" },
    { 915148800, 1999, 5, "1999-01-01 Friday" },
    { 946684800, 2000, 6, "2000-01-01 Saturday (leap century)" },
    { 978307200, 2001, 1, "2001-01-01 Monday" },
    { 4102444800, 2100, 5, "2100-01-01 Friday (non-leap century)" },
    { 13569465600LL, 2400, 6, "2400-01-01 Saturday (leap century)" },
  };

  for (const auto& tc : cases) {
    rs_time_t seconds = tc.timestamp;
    struct rs_tm* tm_data = rs_gmtime(&seconds);
    ASSERT_NE(tm_data, nullptr) << tc.description;
    EXPECT_EQ(tm_data->tm_year, tc.year - 1900) << tc.description;
    EXPECT_EQ(tm_data->tm_mon, 0) << tc.description;
    EXPECT_EQ(tm_data->tm_mday, 1) << tc.description;
    EXPECT_EQ(tm_data->tm_wday, tc.wday) << tc.description;
    EXPECT_EQ(tm_data->tm_yday, 0) << tc.description;
  }
}

TEST(gmtime_r, toolow)
{
  rs_time_t timestamp = ((time_t)INT_MIN - 70) * 31536000 +
                        (((time_t)INT_MIN - 72) / 4) * 86400 -
                        (((time_t)INT_MIN - 100) / 100) * 86400 +
                        (((time_t)INT_MIN - 100) / 400) * 86400 - 1;
  struct rs_tm tm;
  ASSERT_EQ(NULL, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(EOVERFLOW, rs_errno);
}

TEST(gmtime_r, lowest)
{
  rs_time_t timestamp = ((time_t)INT_MIN - 70) * 31536000 +
                        (((time_t)INT_MIN - 72) / 4) * 86400 -
                        (((time_t)INT_MIN - 100) / 100) * 86400 +
                        (((time_t)INT_MIN - 100) / 400) * 86400;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(0, tm.tm_sec);
  ASSERT_EQ(0, tm.tm_min);
  ASSERT_EQ(0, tm.tm_hour);
  ASSERT_EQ(1, tm.tm_mday);
  ASSERT_EQ(0, tm.tm_mon);
  ASSERT_EQ(INT_MIN, tm.tm_year);
  ASSERT_EQ(0, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);

  ASSERT_EQ(0, tm.tm_gmtoff);
  ASSERT_STREQ("UTC", tm.tm_zone);

  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, past)
{
  rs_time_t timestamp = -18573429472149;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(51, tm.tm_sec);
  ASSERT_EQ(30, tm.tm_min);
  ASSERT_EQ(11, tm.tm_hour);
  ASSERT_EQ(14, tm.tm_mday);
  ASSERT_EQ(5, tm.tm_mon);
  ASSERT_EQ(-588499, tm.tm_year);
  ASSERT_EQ(0, tm.tm_wday);
  ASSERT_EQ(164, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, just_before_epoch)
{
  rs_time_t timestamp = -1;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(59, tm.tm_sec);
  ASSERT_EQ(59, tm.tm_min);
  ASSERT_EQ(23, tm.tm_hour);
  ASSERT_EQ(31, tm.tm_mday);
  ASSERT_EQ(11, tm.tm_mon);
  ASSERT_EQ(69, tm.tm_year);
  ASSERT_EQ(3, tm.tm_wday);
  ASSERT_EQ(364, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, epoch)
{
  rs_time_t timestamp = 0;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(0, tm.tm_sec);
  ASSERT_EQ(0, tm.tm_min);
  ASSERT_EQ(0, tm.tm_hour);
  ASSERT_EQ(1, tm.tm_mday);
  ASSERT_EQ(0, tm.tm_mon);
  ASSERT_EQ(70, tm.tm_year);
  ASSERT_EQ(4, tm.tm_wday);
  ASSERT_EQ(0, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, recent)
{
  rs_time_t timestamp = 1411970367;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(27, tm.tm_sec);
  ASSERT_EQ(59, tm.tm_min);
  ASSERT_EQ(5, tm.tm_hour);
  ASSERT_EQ(29, tm.tm_mday);
  ASSERT_EQ(8, tm.tm_mon);
  ASSERT_EQ(114, tm.tm_year);
  ASSERT_EQ(1, tm.tm_wday);
  ASSERT_EQ(271, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, future)
{
  rs_time_t timestamp = 18573429472149;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(9, tm.tm_sec);
  ASSERT_EQ(29, tm.tm_min);
  ASSERT_EQ(12, tm.tm_hour);
  ASSERT_EQ(20, tm.tm_mday);
  ASSERT_EQ(6, tm.tm_mon);
  ASSERT_EQ(588638, tm.tm_year);
  ASSERT_EQ(0, tm.tm_wday);
  ASSERT_EQ(200, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, highest)
{
  rs_time_t timestamp = ((time_t)INT_MAX - 69) * 31536000 +
                        (((time_t)INT_MAX - 68) / 4) * 86400 -
                        ((time_t)INT_MAX / 100) * 86400 +
                        (((time_t)INT_MAX + 300) / 400) * 86400 - 1;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(59, tm.tm_sec);
  ASSERT_EQ(59, tm.tm_min);
  ASSERT_EQ(23, tm.tm_hour);
  ASSERT_EQ(31, tm.tm_mday);
  ASSERT_EQ(11, tm.tm_mon);
  ASSERT_EQ(INT_MAX, tm.tm_year);
  ASSERT_TRUE(tm.tm_yday == 364 || tm.tm_yday == 365);
  ASSERT_EQ(0, tm.tm_isdst);
  ASSERT_EQ(timestamp, rs_timegm(&tm));
}

TEST(gmtime_r, toohigh)
{
  rs_time_t timestamp =
    ((time_t)INT_MAX - 69) * 31536000 + (((time_t)INT_MAX - 68) / 4) * 86400 -
    ((time_t)INT_MAX / 100) * 86400 + (((time_t)INT_MAX + 300) / 400) * 86400;
  struct rs_tm tm;
  ASSERT_EQ(NULL, rs_gmtime_r(&timestamp, &tm));
  ASSERT_EQ(EOVERFLOW, rs_errno);
}

TEST(localtime, kyiv)
{
  rs_setenv("TZ", "Europe/Kyiv", 1);

  rs_tzset();

  ASSERT_EQ(rs_timezone, -7200);

  rs_time_t t = 3196293403;
  struct rs_tm* tm = rs_localtime(&t);

  ASSERT_NE(tm, nullptr);
  ASSERT_EQ(tm->tm_isdst, 1);
  ASSERT_EQ(tm->tm_gmtoff, 10800);
  ASSERT_STREQ(tm->tm_zone, "EEST");
  ASSERT_EQ(t, rs_mktime(tm));

  rs_clearenv();
  rs_tzset();

  ASSERT_STREQ("UTC", rs_tzname[0]);
  ASSERT_STREQ("", rs_tzname[1]);
}

TEST(localtime_r, recent)
{
  rs_clearenv();

  rs_time_t timestamp = 1416494251;
  struct rs_tm tm;
  ASSERT_EQ(&tm, rs_localtime_r(&timestamp, &tm));
  ASSERT_EQ(31, tm.tm_sec);
  ASSERT_EQ(37, tm.tm_min);
  ASSERT_EQ(14, tm.tm_hour);
  ASSERT_EQ(20, tm.tm_mday);
  ASSERT_EQ(10, tm.tm_mon);
  ASSERT_EQ(114, tm.tm_year);
  ASSERT_EQ(4, tm.tm_wday);
  ASSERT_EQ(323, tm.tm_yday);
  ASSERT_EQ(0, tm.tm_isdst);

  ASSERT_EQ(0, tm.tm_gmtoff);
  ASSERT_STREQ("UTC", tm.tm_zone);

  ASSERT_EQ(timestamp, rs_mktime(&tm));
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

TEST(mktime, empty_tz)
{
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
