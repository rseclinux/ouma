#include "common.h"
#include <climits>

extern "C"
{
  unsigned int rs_stdc_leading_zeros_uc(unsigned char value);
  unsigned int rs_stdc_leading_zeros_us(unsigned short value);
  unsigned int rs_stdc_leading_zeros_ui(unsigned int value);
  unsigned int rs_stdc_leading_zeros_ul(unsigned long int value);
  unsigned int rs_stdc_leading_zeros_ull(unsigned long long int value);

  unsigned int rs_stdc_leading_ones_uc(unsigned char value);
  unsigned int rs_stdc_leading_ones_us(unsigned short value);
  unsigned int rs_stdc_leading_ones_ui(unsigned int value);
  unsigned int rs_stdc_leading_ones_ul(unsigned long int value);
  unsigned int rs_stdc_leading_ones_ull(unsigned long long int value);

  unsigned int rs_stdc_trailing_zeros_uc(unsigned char value);
  unsigned int rs_stdc_trailing_zeros_us(unsigned short value);
  unsigned int rs_stdc_trailing_zeros_ui(unsigned int value);
  unsigned int rs_stdc_trailing_zeros_ul(unsigned long int value);
  unsigned int rs_stdc_trailing_zeros_ull(unsigned long long int value);

  unsigned int rs_stdc_trailing_ones_uc(unsigned char value);
  unsigned int rs_stdc_trailing_ones_us(unsigned short value);
  unsigned int rs_stdc_trailing_ones_ui(unsigned int value);
  unsigned int rs_stdc_trailing_ones_ul(unsigned long int value);
  unsigned int rs_stdc_trailing_ones_ull(unsigned long long int value);

  unsigned int rs_stdc_first_leading_zero_uc(unsigned char value);
  unsigned int rs_stdc_first_leading_zero_us(unsigned short value);
  unsigned int rs_stdc_first_leading_zero_ui(unsigned int value);
  unsigned int rs_stdc_first_leading_zero_ul(unsigned long int value);
  unsigned int rs_stdc_first_leading_zero_ull(unsigned long long int value);

  unsigned int rs_stdc_first_leading_one_uc(unsigned char value);
  unsigned int rs_stdc_first_leading_one_us(unsigned short value);
  unsigned int rs_stdc_first_leading_one_ui(unsigned int value);
  unsigned int rs_stdc_first_leading_one_ul(unsigned long int value);
  unsigned int rs_stdc_first_leading_one_ull(unsigned long long int value);

  unsigned int rs_stdc_first_trailing_zero_uc(unsigned char value);
  unsigned int rs_stdc_first_trailing_zero_us(unsigned short value);
  unsigned int rs_stdc_first_trailing_zero_ui(unsigned int value);
  unsigned int rs_stdc_first_trailing_zero_ul(unsigned long int value);
  unsigned int rs_stdc_first_trailing_zero_ull(unsigned long long int value);

  unsigned int rs_stdc_first_trailing_one_uc(unsigned char value);
  unsigned int rs_stdc_first_trailing_one_us(unsigned short value);
  unsigned int rs_stdc_first_trailing_one_ui(unsigned int value);
  unsigned int rs_stdc_first_trailing_one_ul(unsigned long int value);
  unsigned int rs_stdc_first_trailing_one_ull(unsigned long long int value);

  unsigned int rs_stdc_count_zeros_uc(unsigned char value);
  unsigned int rs_stdc_count_zeros_us(unsigned short value);
  unsigned int rs_stdc_count_zeros_ui(unsigned int value);
  unsigned int rs_stdc_count_zeros_ul(unsigned long int value);
  unsigned int rs_stdc_count_zeros_ull(unsigned long long int value);

  unsigned int rs_stdc_count_ones_uc(unsigned char value);
  unsigned int rs_stdc_count_ones_us(unsigned short value);
  unsigned int rs_stdc_count_ones_ui(unsigned int value);
  unsigned int rs_stdc_count_ones_ul(unsigned long int value);
  unsigned int rs_stdc_count_ones_ull(unsigned long long int value);

  bool rs_stdc_has_single_bit_uc(unsigned char value);
  bool rs_stdc_has_single_bit_us(unsigned short value);
  bool rs_stdc_has_single_bit_ui(unsigned int value);
  bool rs_stdc_has_single_bit_ul(unsigned long int value);
  bool rs_stdc_has_single_bit_ull(unsigned long long int value);

  unsigned int rs_stdc_bit_width_uc(unsigned char value);
  unsigned int rs_stdc_bit_width_us(unsigned short value);
  unsigned int rs_stdc_bit_width_ui(unsigned int value);
  unsigned int rs_stdc_bit_width_ul(unsigned long int value);
  unsigned int rs_stdc_bit_width_ull(unsigned long long int value);

  unsigned char rs_stdc_bit_floor_uc(unsigned char value);
  unsigned short rs_stdc_bit_floor_us(unsigned short value);
  unsigned int rs_stdc_bit_floor_ui(unsigned int value);
  unsigned long int rs_stdc_bit_floor_ul(unsigned long int value);
  unsigned long long int rs_stdc_bit_floor_ull(unsigned long long int value);

  unsigned char rs_stdc_bit_ceil_uc(unsigned char value);
  unsigned short rs_stdc_bit_ceil_us(unsigned short value);
  unsigned int rs_stdc_bit_ceil_ui(unsigned int value);
  unsigned long int rs_stdc_bit_ceil_ul(unsigned long int value);
  unsigned long long int rs_stdc_bit_ceil_ull(unsigned long long int value);
}

#define STDBIT_TEST_BY_TYPE(type, suffix, width, max)                          \
  using unsigned_type_##suffix = unsigned type;                                \
  TEST(stdc_bit_ceil_##suffix, zero)                                           \
  {                                                                            \
    EXPECT_EQ(rs_stdc_bit_ceil_##suffix(0U), static_cast<unsigned type>(1));   \
  }                                                                            \
  TEST(stdc_bit_ceil_##suffix, ones)                                           \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i) {                                   \
      const auto bit = static_cast<unsigned type>(1) << i;                     \
      EXPECT_EQ(rs_stdc_bit_ceil_##suffix(bit), bit);                          \
    }                                                                          \
  }                                                                            \
  TEST(stdc_bit_ceil_##suffix, one_less_than_pows_two)                         \
  {                                                                            \
    for (unsigned i = 2U; i != width; ++i) {                                   \
      const auto bit = static_cast<unsigned type>(1) << i;                     \
      EXPECT_EQ(rs_stdc_bit_ceil_##suffix(bit - 1), bit);                      \
    }                                                                          \
  }                                                                            \
  TEST(stdc_bit_ceil_##suffix, one_more_than_pows_two)                         \
  {                                                                            \
    for (unsigned i = 1U; i != width - 1; ++i) {                               \
      const auto bit = static_cast<unsigned type>(1) << i;                     \
      EXPECT_EQ(rs_stdc_bit_ceil_##suffix(bit + 1), bit << 1);                 \
    }                                                                          \
  }                                                                            \
  TEST(stdc_bit_floor_##suffix, zero)                                          \
  {                                                                            \
    EXPECT_EQ(rs_stdc_bit_floor_##suffix(0U), static_cast<unsigned type>(0));  \
  }                                                                            \
  TEST(stdc_bit_floor_##suffix, ones)                                          \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_bit_floor_##suffix(max >> i),                          \
                static_cast<unsigned type>(1) << (width - i - 1));             \
  }                                                                            \
  TEST(stdc_bit_width_##suffix, zero)                                          \
  {                                                                            \
    EXPECT_EQ(rs_stdc_bit_width_##suffix(0U), 0U);                             \
  }                                                                            \
  TEST(stdc_bit_width_##suffix, ones)                                          \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_bit_width_##suffix(max >> i), width - i);              \
  }                                                                            \
  TEST(stdc_has_single_bit_##suffix, zero)                                     \
  {                                                                            \
    EXPECT_EQ(rs_stdc_has_single_bit_##suffix(0U), false);                     \
  }                                                                            \
  TEST(stdc_has_single_bit_##suffix, one_hot)                                  \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(                                                               \
        rs_stdc_has_single_bit_##suffix(static_cast<unsigned type>(1) << i),   \
        true);                                                                 \
  }                                                                            \
  TEST(stdc_count_ones_##suffix, zero)                                         \
  {                                                                            \
    EXPECT_EQ(rs_stdc_count_ones_##suffix(0U), 0U);                            \
  }                                                                            \
  TEST(stdc_count_ones_##suffix, ones)                                         \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_count_ones_##suffix(max >> i), width - i);             \
  }                                                                            \
  TEST(stdc_count_zeros_##suffix, zero)                                        \
  {                                                                            \
    EXPECT_EQ(rs_stdc_count_zeros_##suffix(0U), static_cast<unsigned>(width)); \
  }                                                                            \
  TEST(stdc_count_zeros_##suffix, ones)                                        \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_count_zeros_##suffix(max >> i), i);                    \
  }                                                                            \
  TEST(stdc_first_trailing_one_##suffix, all)                                  \
  {                                                                            \
    EXPECT_EQ(rs_stdc_first_trailing_one_##suffix(max), 1U);                   \
  }                                                                            \
  TEST(stdc_first_trailing_one_##suffix, one_hot)                              \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_first_trailing_one_##suffix(                           \
                  static_cast<unsigned type>(1) << i),                         \
                i + 1);                                                        \
  }                                                                            \
  TEST(stdc_first_trailing_zero_##suffix, all)                                 \
  {                                                                            \
    EXPECT_EQ(rs_stdc_first_trailing_zero_##suffix(max), 0U);                  \
  }                                                                            \
  TEST(stdc_first_trailing_zero_##suffix, zero_hot)                            \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(                                                               \
        rs_stdc_first_trailing_zero_##suffix(                                  \
          static_cast<unsigned type>(~(static_cast<unsigned type>(1) << i))),  \
        i + 1);                                                                \
  }                                                                            \
  TEST(stdc_first_leading_one_##suffix, zero)                                  \
  {                                                                            \
    EXPECT_EQ(rs_stdc_first_leading_one_##suffix(0U), 0U);                     \
  }                                                                            \
  TEST(stdc_first_leading_one_##suffix, one_hot)                               \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_first_leading_one_##suffix(                            \
                  static_cast<unsigned type>(1) << i),                         \
                width - i);                                                    \
  }                                                                            \
  TEST(stdc_first_leading_zero_##suffix, all)                                  \
  {                                                                            \
    EXPECT_EQ(rs_stdc_first_leading_zero_##suffix(max), 0U);                   \
  }                                                                            \
  TEST(stdc_first_leading_zero_##suffix, zero_hot)                             \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(                                                               \
        rs_stdc_first_leading_zero_##suffix(                                   \
          static_cast<unsigned type>(~(static_cast<unsigned type>(1) << i))),  \
        width - i);                                                            \
  }                                                                            \
  TEST(stdc_trailing_ones_##suffix, all)                                       \
  {                                                                            \
    EXPECT_EQ(rs_stdc_trailing_ones_##suffix(max),                             \
              static_cast<unsigned>(width));                                   \
  }                                                                            \
  TEST(stdc_trailing_ones_##suffix, zero_hot)                                  \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_trailing_ones_##suffix(static_cast<unsigned type>(     \
                  ~(static_cast<unsigned type>(1) << i))),                     \
                i);                                                            \
  }                                                                            \
  TEST(stdc_trailing_zeros_##suffix, zero)                                     \
  {                                                                            \
    EXPECT_EQ(rs_stdc_trailing_zeros_##suffix(0U),                             \
              static_cast<unsigned>(width));                                   \
  }                                                                            \
  TEST(stdc_trailing_zeros_##suffix, one_hot)                                  \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(                                                               \
        rs_stdc_trailing_zeros_##suffix(static_cast<unsigned type>(1) << i),   \
        i);                                                                    \
  }                                                                            \
  TEST(stdc_leading_ones_##suffix, all)                                        \
  {                                                                            \
    EXPECT_EQ(rs_stdc_leading_ones_##suffix(max),                              \
              static_cast<unsigned>(width));                                   \
  }                                                                            \
  TEST(stdc_leading_ones_##suffix, zero_hot)                                   \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(rs_stdc_leading_ones_##suffix(static_cast<unsigned type>(      \
                  ~(static_cast<unsigned type>(1) << i))),                     \
                width - i - 1U);                                               \
  }                                                                            \
  TEST(stdc_leading_zeros_##suffix, zero)                                      \
  {                                                                            \
    EXPECT_EQ(rs_stdc_leading_zeros_##suffix(0U),                              \
              static_cast<unsigned>(width));                                   \
  }                                                                            \
  TEST(stdc_leading_zeros_##suffix, one_hot)                                   \
  {                                                                            \
    for (unsigned i = 0U; i != width; ++i)                                     \
      EXPECT_EQ(                                                               \
        rs_stdc_leading_zeros_##suffix(static_cast<unsigned type>(1) << i),    \
        width - i - 1U);                                                       \
  }

STDBIT_TEST_BY_TYPE(char, uc, UCHAR_WIDTH, UCHAR_MAX)
STDBIT_TEST_BY_TYPE(short, us, USHRT_WIDTH, USHRT_MAX)
STDBIT_TEST_BY_TYPE(int, ui, UINT_WIDTH, UINT_MAX)
STDBIT_TEST_BY_TYPE(long, ul, ULONG_WIDTH, ULONG_MAX)
STDBIT_TEST_BY_TYPE(long long, ull, ULLONG_WIDTH, ULLONG_MAX)
