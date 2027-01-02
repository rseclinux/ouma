#include "common.h"
#include "common_locale.h"

#include <array>
#include <cerrno>
#include <climits>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <gtest/gtest.h>
#include <unistd.h>

typedef int64_t rs_off_t;

typedef struct
{
  rs_off_t offset;
} rs_fpos_t;

typedef ssize_t
rs_cookie_read_function_t(void* __cookie, char* __buf, size_t __nbytes);
typedef ssize_t
rs_cookie_write_function_t(void* __cookie, const char* __buf, size_t __nbytes);
typedef int
rs_cookie_seek_function_t(void* __cookie, rs_off_t* __pos, int __w);
typedef int
rs_cookie_close_function_t(void* __cookie);

typedef struct
{
  rs_cookie_read_function_t* read;
  rs_cookie_write_function_t* write;
  rs_cookie_seek_function_t* seek;
  rs_cookie_close_function_t* close;
} rs_cookie_io_functions_t;

extern "C"
{
  extern RS_FILE* rs_stderr;
  extern RS_FILE* rs_stdin;
  extern RS_FILE* rs_stdout;

  RS_FILE* rs_fopen(const char* filename, const char* mode);
  RS_FILE* rs_fdopen(int, const char*);
  RS_FILE* rs_freopen(const char* filename, const char* mode, RS_FILE* stream);

  int rs_fclose(RS_FILE* stream);
  int rs_fflush(RS_FILE* stream);
  int rs_setvbuf(RS_FILE* stream, char* buffer, int mode, size_t size);
  size_t rs_fread(void* buffer, size_t size, size_t count, RS_FILE* stream);
  size_t rs_fwrite(const void*, size_t, size_t, RS_FILE*);
  int rs_fgetc(RS_FILE* stream);
  char* rs_fgets(char* str, int count, RS_FILE* stream);
  int rs_ungetc(int ch, RS_FILE* stream);
  int rs_fputc(int ch, RS_FILE* stream);
  int rs_fputs(const char* str, RS_FILE* stream);
  int rs_puts(const char* str);
  long rs_ftell(RS_FILE* stream);
  rs_off_t rs_ftello(RS_FILE*);
  int rs_fgetpos(RS_FILE* stream, rs_fpos_t* pos);
  int rs_fseek(RS_FILE* stream, long offset, int origin);
  int rs_fseeko(RS_FILE*, rs_off_t, int);
  int rs_fsetpos(RS_FILE* stream, const rs_fpos_t* pos);
  void rs_rewind(RS_FILE* stream);
  int rs_feof(RS_FILE* stream);
  int rs_ferror(RS_FILE* stream);
  void rs_clearerr(RS_FILE* stream);
  int rs_fileno(RS_FILE*);

  void rs_flockfile(RS_FILE*);
  int rs_ftrylockfile(RS_FILE*);
  void rs_funlockfile(RS_FILE*);

  int rs_fflush_unlocked(RS_FILE*);
  size_t rs_fread_unlocked(void*, size_t, size_t, RS_FILE*);
  size_t rs_fwrite_unlocked(const void*, size_t, size_t, RS_FILE*);
  int rs_fgetc_unlocked(RS_FILE*);
  int rs_fputc_unlocked(int, RS_FILE*);
  char* rs_fgets_unlocked(char*, int, RS_FILE*);
  int rs_fputs_unlocked(const char*, RS_FILE*);
  int rs_puts_unlocked(const char* str);
  int rs_feof_unlocked(RS_FILE* stream);
  int rs_ferror_unlocked(RS_FILE* stream);
  void rs_clearerr_unlocked(RS_FILE* stream);
  int rs_fileno_unlocked(RS_FILE*);
  int rs_ungetc_unlocked(int ch, RS_FILE* stream);

  int rs_fscanf(RS_FILE* stream, const char* format, ...);
  int rs_fwscanf(RS_FILE* stream, const wchar_t* format, ...);

  int rs_fprintf(RS_FILE* stream, const char* format, ...);
  int rs_fwprintf(RS_FILE* stream, const wchar_t* format, ...);

  char* ctermid(char*);
  int rs_dprintf(int, const char*, ...);
  RS_FILE* rs_open_memstream(char** ptr, size_t* sizeloc);
  ssize_t rs_getdelim(char** lineptr, size_t* n, int delimitet, RS_FILE* steam);
  RS_FILE* rs_fmemopen(void*, size_t, const char*);
  int rs_getw(RS_FILE* stream);
  int rs_putw(int w, RS_FILE* stream);

  // BSD/GNU
  int rs_fcloseall(void);
  int rs_fpurge(RS_FILE* fp);
#if 0
  RS_FILE* rs_funopen(const void* cookie,
                      int (*readfn)(void* cookie, char* buf, int size),
                      int (*writefn)(void* cookie, const char* buf, int size),
                      off_t (*seekfn)(void* cookie, off_t offset, int whence),
                      int (*closefn)(void* cookie));
  char* rs_fgetln(RS_FILE* fp, size_t* lenp);
  RS_FILE* rs_fopencookie(void* cookie,
                          const char* mode,
                          rs_cookie_io_functions_t io_funcs);
#endif

  int rs_fwide(RS_FILE* stream, int mode);
  wint_t rs_fgetwc(RS_FILE* stream);
  wint_t rs_fgetwc_unlocked(RS_FILE*);
  wchar_t* rs_fgetws(wchar_t* str, int count, RS_FILE* stream);
  wchar_t* rs_fgetws_unlocked(wchar_t* str, int count, RS_FILE* stream);
  wint_t rs_fputwc(wchar_t ch, RS_FILE* stream);
  wint_t rs_fputwc_unlocked(wchar_t, RS_FILE*);
  int rs_fputws(const wchar_t* str, RS_FILE* stream);
  int rs_fputws_unlocked(const wchar_t* str, RS_FILE* stream);
  wint_t rs_ungetwc(wint_t ch, RS_FILE* stream);
  wint_t rs_ungetwc_unlocked(wint_t ch, RS_FILE* stream);
#if 0
  wchar_t* rs_fgetwln(RS_FILE* stream, size_t* len);
  ssize_t rs_getwdelim(wchar_t** lineptr,
                       size_t* n,
                       wint_t delimiter,
                       RS_FILE* stream);
  //RS_FILE* rs_open_wmemstream(wchar_t** ptr, size_t* sizeloc);
  int rs_dwprintf(int, const wchar_t*, ...);
#endif
}

#define rs_fropen(cookie, fn) rs_funopen(cookie, fn, NULL, NULL, NULL)
#define rs_fwopen(cookie, fn) rs_funopen(cookie, NULL, fn, NULL, NULL)

#define rs_setbuf(stream, buf)                                                 \
  do {                                                                         \
    (void)rs_setvbuf(stream, buf, buf != NULL ? _IOFBF : _IONBF, BUFSIZ);      \
  } while (0)
#define rs_setbuffer(stream, buf, size)                                        \
  do {                                                                         \
    (void)rs_setvbuf(stream, buf, buf ? _IOFBF : _IONBF, size);                \
  } while (0)
#define rs_setlinebuf(stream) rs_setvbuf(stream, NULL, _IOLBF, 0)

#define rs_getc(stream) rs_fgetc(stream)
#define rs_getchar() rs_fgetc(rs_stdin)

#define rs_getc_unlocked(stream) rs_fgetc_unlocked(stream)
#define rs_getchar_unlocked() rs_fgetc_unlocked(rs_stdin)

#define rs_putc(ch, stream) rs_fputc(ch, stream)
#define rs_putchar(ch) rs_fputc(ch, rs_stdout)

#define rs_putc_unlocked(ch, stream) rs_fputc_unlocked(ch, stream)
#define rs_putchar_unlocked(ch) rs_fputc_unlocked(ch, rs_stdout)
#define rs_getline(lineptr, n, stream) rs_getdelim(lineptr, n, '\n', stream)

#define rs_getwc(stream) rs_fgetwc(stream)
#define rs_getwchar() rs_fgetwc(rs_stdin)
#define rs_getwc_unlocked(stream) rs_fgetwc_unlocked(stream)
#define rs_getwchar_unlocked() rs_fgetwc_unlocked(rs_stdin)

#define rs_putwc(ch, stream) rs_fputwc(ch, stream)
#define rs_putwchar(ch) rs_fputwc(ch, rs_stdout)
#define rs_putwc_unlocked(ch, stream) rs_fputwc_unlocked(ch, stream)
#define rs_putwchar_unlocked(ch) rs_fputwc_unlocked(ch, rs_stdout)

#define rs_getwline(lineptr, n, stream) rs_getwdelim(lineptr, n, L'\n', stream)

static const char* path = "waaaa";

TEST(fopen, errors)
{
  static const char* mode[] = { "x",  "xr",   "xr", "+r+", "R",
                                "W+", " aXX", "Xr", " r+", "" };

  char buf[PATH_MAX + 1];
  size_t i;
  RS_FILE* f;

  f = rs_fopen(path, "w+");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_fclose(f) == 0);

  /*
   * Note that also "invalid" characters
   * may follow the mode-string whenever
   * the first character is valid.
   */
  for (i = 0; i < nitems(mode); i++) {

    errno = 0;
    f = rs_fopen(path, mode[i]);

    if (f == NULL && errno == EINVAL)
      continue;

    if (f != NULL)
      (void)rs_fclose(f);
  }

  (void)unlink(path);
  (void)memset(buf, 'x', sizeof(buf));

  rs_errno = 0;
  ASSERT_TRUE(rs_fopen("/usr/bin", "w") == NULL);
  ASSERT_EQ(rs_errno, EISDIR);

  rs_errno = 0;
  ASSERT_TRUE(rs_fopen("/a/b/c/d/e/f", "r") == NULL);
  ASSERT_EQ(rs_errno, ENOENT);

  rs_errno = 0;
  ASSERT_TRUE(rs_fopen(buf, "r+") == NULL);
  ASSERT_EQ(rs_errno, ENAMETOOLONG);

  (void)unlink(path);
}

TEST(fopen, append)
{
  char buf[15];
  RS_FILE* f;

  (void)memset(buf, 'x', sizeof(buf));

  f = rs_fopen(path, "w+");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_fwrite("garbage", 1, 7, f) == 7);
  ASSERT_TRUE(rs_fclose(f) == 0);

  f = rs_fopen(path, "a");

  ASSERT_TRUE(rs_fwrite("garbage", 1, 7, f) == 7);
  ASSERT_TRUE(rs_fclose(f) == 0);

  f = rs_fopen(path, "r");

  ASSERT_TRUE(rs_fread(buf, 1, sizeof(buf), f) == 14);
  ASSERT_TRUE(strncmp(buf, "garbagegarbage", 14) == 0);

  ASSERT_TRUE(rs_fclose(f) == 0);
  ASSERT_TRUE(unlink(path) == 0);

  (void)unlink(path);
}

TEST(fopen, mode)
{
  size_t i;
  RS_FILE* f;

  static const char* mode[] = { "r",  "r+",  "w",  "w+",  "a",  "a+",
                                "rb", "r+b", "wb", "w+b", "ab", "a+b",
                                "re", "r+e", "we", "w+e", "ae", "a+e" };

  f = rs_fopen(path, "w+");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_fclose(f) == 0);

  /*
   * Verify that various modes work.
   */
  for (i = 0; i < nitems(mode); i++) {

    f = rs_fopen(path, mode[i]);

    if (f != NULL) {
      ASSERT_TRUE(rs_fclose(f) == 0);
      continue;
    }
  }

  (void)unlink(path);
}

TEST(fopen, perm)
{

  rs_errno = 0;
  ASSERT_TRUE(rs_fopen("/bin/ls", "a+") == NULL);
  ASSERT_EQ(rs_errno, EACCES);

  rs_errno = 0;
  ASSERT_TRUE(rs_fopen("/bin/ls", "w+") == NULL);
  ASSERT_EQ(rs_errno, EACCES);
}

TEST(fopen, seek)
{
  RS_FILE* f;

  f = rs_fopen(path, "w+");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_fwrite("garbage", 1, 7, f) == 7);
  ASSERT_TRUE(rs_fclose(f) == 0);

  f = rs_fopen(path, "r");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_ftello(f) == 0);
  ASSERT_TRUE(rs_fclose(f) == 0);

  f = rs_fopen(path, "a");

  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_ftello(f) == 7);
  ASSERT_TRUE(rs_fclose(f) == 0);
  ASSERT_TRUE(unlink(path) == 0);
}

TEST(fflush, seek)
{
  char buf[12];
  int fd = -1;
  RS_FILE* f;

  /*
   * IEEE Std 1003.1-2008:
   *
   * "For a stream open for reading, if the file
   *  is not already at EOF, and the file is one
   *  capable of seeking, the file offset of the
   *  underlying open file description shall be
   *  adjusted so that the next operation on the
   *  open file description deals with the byte
   *  after the last one read from or written to
   *  the stream being flushed."
   */
  f = rs_fopen(path, "w");
  ASSERT_TRUE(f != NULL);

  ASSERT_TRUE(rs_fwrite("garbage", 1, 7, f) == 7);
  ASSERT_TRUE(rs_fclose(f) == 0);

  f = rs_fopen(path, "r+");
  ASSERT_TRUE(f != NULL);

  fd = rs_fileno(f);
  ASSERT_TRUE(fd != -1);

  ASSERT_TRUE(rs_fread(buf, 1, 3, f) == 3);
  ASSERT_TRUE(rs_fflush(f) == 0);
  ASSERT_TRUE(rs_fseek(f, 0, SEEK_CUR) == 0);

  /*
   * Verify that the offsets are right and that
   * a read operation resumes at the correct location.
   */
  ASSERT_TRUE(rs_ftell(f) == 3);
  ASSERT_TRUE(lseek(fd, 0, SEEK_CUR) == 3);
  ASSERT_TRUE(rs_fgetc(f) == 'b');

  ASSERT_TRUE(rs_fclose(f) == 0);
  ASSERT_TRUE(unlink(path) == 0);
}

TEST(fflush, success)
{
  RS_FILE* fp = rs_fopen(path, "w+");
  ASSERT_TRUE(fp);

  // File descriptor position should be synced when flushing.
  ASSERT_EQ(0, rs_fseeko(fp, 5, SEEK_SET));
  ASSERT_EQ(0, rs_fflush(fp));
  ASSERT_EQ(5, lseek(rs_fileno(fp), 0, SEEK_CUR));

  // Write buffer should be written when flushing.
  ASSERT_EQ(0, rs_fputs("Hello", fp));
  ASSERT_EQ(0, rs_fflush(fp));
  ASSERT_EQ(10, lseek(rs_fileno(fp), 0, SEEK_CUR));
  char buf[11];
  ASSERT_EQ(10, pread(rs_fileno(fp), buf, sizeof(buf), 0));
  buf[10] = '\0';
  ASSERT_THAT(buf, testing::ElementsAreArray("\0\0\0\0\0Hello"));

  ASSERT_EQ(0, rs_fclose(fp));
  ASSERT_TRUE(unlink(path) == 0);
}

#if 0 // TODO: fpurge
TEST(fflush, fpurge)
{
	RS_FILE *f;

	f = rs_fopen(path, "w");
	ASSERT_TRUE(f != NULL);
	ASSERT_TRUE(rs_fclose(f) == 0);

	rs_errno = 0;
	ASSERT_TRUE(rs_fpurge(f) == EOF);
	ASSERT_EQ(EBADF, rs_errno);

	(void)unlink(path);
}
#endif

TEST(fclose, double)
{
  RS_FILE* f;

  f = rs_fopen(path, "w");
  ASSERT_TRUE(f != NULL);
  ASSERT_TRUE(rs_fclose(f) == 0);
  ASSERT_TRUE(rs_fclose(f) == EOF);

  (void)unlink(path);
}

static inline void
make_content(const char* s)
{
  FILE* fp = fopen(path, "w");
  ASSERT_TRUE(fp);

  ASSERT_GT(write(fileno(fp), s, strlen(s)), 0);

  fclose(fp);
}

TEST(setvbuf, nbf)
{
  RS_FILE* fw = rs_fopen(path, "w");
  ASSERT_FALSE(fw == nullptr);
  char buffer[BUFSIZ];
  ASSERT_EQ(rs_setvbuf(fw, buffer, _IONBF, BUFSIZ), 0);

  RS_FILE* fr = rs_fopen(path, "r");
  ASSERT_FALSE(fr == nullptr);

  constexpr char CONTENT[] = "abcdef";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT);
  for (size_t i = 0; i < CONTENT_SIZE; ++i) {
    ASSERT_EQ(size_t(1), rs_fwrite(CONTENT + i, 1, 1, fw));
    char c;
    ASSERT_EQ(size_t(1), rs_fread(&c, 1, 1, fr));
    ASSERT_EQ(c, CONTENT[i]);
  }

  ASSERT_EQ(0, rs_fclose(fw));
  ASSERT_EQ(0, rs_fclose(fr));

  fr = rs_fopen(path, "r");
  char data[CONTENT_SIZE];
  ASSERT_EQ(rs_setvbuf(fr, buffer, _IONBF, BUFSIZ), 0);
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, fr));
  ASSERT_STREQ(CONTENT, data);
  ASSERT_EQ(0, rs_fclose(fr));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, lbf)
{
  RS_FILE* fw = rs_fopen(path, "w");
  ASSERT_FALSE(fw == nullptr);
  char buffer[BUFSIZ];
  ASSERT_EQ(rs_setvbuf(fw, buffer, _IOLBF, BUFSIZ), 0);

  RS_FILE* fr = rs_fopen(path, "r");
  ASSERT_FALSE(fr == nullptr);

  constexpr char CONTENT[] = "abcdef\n";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT);
  ASSERT_EQ(CONTENT_SIZE, rs_fwrite(CONTENT, 1, CONTENT_SIZE, fw));

  char data[CONTENT_SIZE];
  ASSERT_EQ(CONTENT_SIZE - 1, rs_fread(data, 1, CONTENT_SIZE, fr));
  char c;
  ASSERT_EQ(size_t(0), rs_fread(&c, 1, 1, fr));

  data[CONTENT_SIZE - 1] = '\0';
  ASSERT_STREQ(CONTENT, data);

  ASSERT_EQ(0, rs_fclose(fw));
  ASSERT_EQ(0, rs_fclose(fr));

  fr = rs_fopen(path, "r");
  ASSERT_EQ(rs_setvbuf(fr, buffer, _IOLBF, BUFSIZ), 0);
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, fr));
  ASSERT_STREQ(CONTENT, data);
  ASSERT_EQ(0, rs_fclose(fr));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, fbf)
{
  RS_FILE* f = rs_fopen(path, "w");
  ASSERT_TRUE(f);

  rs_fprintf(f, "Hello");
  struct stat sb;
  ASSERT_EQ(0, fstat(rs_fileno(f), &sb));
  ASSERT_EQ(0, sb.st_size);

  rs_putc('\n', f);
  ASSERT_EQ(0, fstat(rs_fileno(f), &sb));
  ASSERT_EQ(0, sb.st_size);

  rs_fflush(f);
  ASSERT_EQ(0, fstat(rs_fileno(f), &sb));
  ASSERT_EQ(6, sb.st_size);

  ASSERT_EQ(0, rs_fclose(f));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, null_buffer_zero_size_uses_default_full_buffering)
{
  constexpr char CONTENT[] = "abcdef";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT) - 1;

  make_content(CONTENT);

  RS_FILE* fw = rs_fopen(path, "w");
  ASSERT_FALSE(fw == nullptr);
  ASSERT_EQ(rs_setvbuf(fw, nullptr, _IOFBF, 0), 0);

  RS_FILE* fr = rs_fopen(path, "r");
  ASSERT_FALSE(fr == nullptr);

  ASSERT_EQ(CONTENT_SIZE, rs_fwrite(CONTENT, 1, CONTENT_SIZE, fw));

  ASSERT_EQ(0, rs_fflush(fw));

  char data[CONTENT_SIZE + 1] = {};
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, fr));
  ASSERT_STREQ(CONTENT, data);

  ASSERT_EQ(0, rs_fclose(fw));
  ASSERT_EQ(0, rs_fclose(fr));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, null_buffer_zero_size_uses_default_line_buffering)
{
  constexpr char CONTENT[] = "abcdef\n";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT) - 1;

  make_content(CONTENT);

  RS_FILE* fw = rs_fopen(path, "w");
  ASSERT_FALSE(fw == nullptr);
  ASSERT_EQ(rs_setvbuf(fw, nullptr, _IOLBF, 0), 0);

  RS_FILE* fr = rs_fopen(path, "r");
  ASSERT_FALSE(fr == nullptr);

  // The newline should trigger an automatic flush.
  ASSERT_EQ(CONTENT_SIZE, rs_fwrite(CONTENT, 1, CONTENT_SIZE, fw));

  char data[CONTENT_SIZE + 1] = {};
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, fr));
  ASSERT_STREQ(CONTENT, data);

  ASSERT_EQ(0, rs_fclose(fw));
  ASSERT_EQ(0, rs_fclose(fr));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, null_buffer_with_size_stays_buffered)
{
  constexpr char CONTENT[] = "abcdef";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT) - 1;

  make_content(CONTENT);

  RS_FILE* fw = rs_fopen(path, "w");
  ASSERT_FALSE(fw == nullptr);
  ASSERT_EQ(rs_setvbuf(fw, nullptr, _IOFBF, 16), 0);

  RS_FILE* fr = rs_fopen(path, "r");
  ASSERT_FALSE(fr == nullptr);

  ASSERT_EQ(CONTENT_SIZE, rs_fwrite(CONTENT, 1, CONTENT_SIZE, fw));
  char data[CONTENT_SIZE + 1] = {};
  ASSERT_EQ(size_t(0), rs_fread(data, 1, CONTENT_SIZE, fr));

  ASSERT_EQ(0, rs_fflush(fw));
  rs_clearerr(fr);
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, fr));
  ASSERT_STREQ(CONTENT, data);

  ASSERT_EQ(0, rs_fclose(fw));
  ASSERT_EQ(0, rs_fclose(fr));
  ASSERT_EQ(unlink(path), 0);
}

TEST(setvbuf, invalid_mode)
{
  make_content("Slava Ukraine");
  RS_FILE* f = rs_fopen(path, "w");
  ASSERT_FALSE(f == nullptr);
  char buf[BUFSIZ];
  ASSERT_NE(rs_setvbuf(f, buf, _IOFBF + _IOLBF + _IONBF, BUFSIZ), 0);
  ASSERT_ERRNO_EQ(EINVAL);

  ASSERT_EQ(0, rs_fclose(f));
  ASSERT_EQ(unlink(path), 0);
}

// Adapted from picolibc:
// test/test-stdio/test-fread-fwrite.c
// Copyright © 2023 Keith Packard
// SPDX-License-Identifier: BSD-3-Clause

namespace {

constexpr size_t FREAD_FWRITE_BUF_SIZE = 2048;

using FreadFwriteBuffer = std::array<uint8_t, FREAD_FWRITE_BUF_SIZE>;

static unsigned long
fread_fwrite_permute(unsigned long input)
{
  return input * 1664525UL + 1013904223UL;
}

static uint8_t
fread_fwrite_test_value(size_t offset, unsigned long generation)
{
  return static_cast<uint8_t>(fread_fwrite_permute(
    static_cast<unsigned long>(offset) * (generation + 1)));
}

static void
fread_fwrite_fill_buf(size_t offset,
                      unsigned long generation,
                      uint8_t* buffer,
                      size_t len)
{
  while (len--) {
    *buffer++ = fread_fwrite_test_value(offset++, generation);
  }
}

static long
fread_fwrite_check_buf(size_t offset,
                       unsigned long generation,
                       const uint8_t* buffer,
                       size_t len)
{
  while (len--) {
    if (fread_fwrite_test_value(offset, generation) != *buffer++) {
      return static_cast<long>(offset);
    }

    ++offset;
  }

  return -1L;
}

static void
fread_fwrite_random_offsets(unsigned long generation,
                            int num_ops,
                            size_t per_op,
                            long* offsets)
{
  for (int i = 0; i < num_ops; ++i) {
    offsets[i] = static_cast<long>(per_op * i);
  }

  for (int i = 0; i < num_ops - 1; ++i) {
    const int j =
      static_cast<int>(
        fread_fwrite_permute(static_cast<unsigned long>(i) *
                             static_cast<unsigned long>(num_ops) *
                             static_cast<unsigned long>(per_op) * generation) %
        static_cast<unsigned long>(num_ops - i)) +
      i;

    const long tmp = offsets[i];
    offsets[i] = offsets[j];
    offsets[j] = tmp;
  }
}

} // namespace

TEST(fread_fwrite, basic)
{
  FreadFwriteBuffer out{};
  FreadFwriteBuffer in{};
  std::array<long, FREAD_FWRITE_BUF_SIZE> offsets{};

  unsigned long generation = 0;

  for (size_t size = 1; size < 16; size <<= 1) {
    const size_t nmemb = FREAD_FWRITE_BUF_SIZE / size;

    for (int order = 0; order < 2; ++order) {
      for (size_t per_op = nmemb; per_op >= 1; per_op /= 2) {
        const int num_ops = static_cast<int>(nmemb / per_op);

        RS_FILE* f = rs_fopen(path, "w");
        ASSERT_NE(f, nullptr);

        fread_fwrite_fill_buf(0, generation, out.data(), FREAD_FWRITE_BUF_SIZE);

        if (order == 0) {
          // Sequential writes.
          for (int op = 0; op < num_ops; ++op) {
            const size_t offset = static_cast<size_t>(op) * size * per_op;

            ASSERT_EQ(per_op, rs_fwrite(out.data() + offset, size, per_op, f))
              << "size=" << size << ", per_op=" << per_op << ", op=" << op;
          }
        } else {
          // Randomized writes.
          fread_fwrite_random_offsets(
            generation, num_ops, per_op, offsets.data());

          rs_off_t offset = 0;

          for (int op = 0; op < num_ops; ++op) {
            const rs_off_t target = static_cast<rs_off_t>(size) * offsets[op];

            ASSERT_EQ(0, rs_fseek(f, target - offset, SEEK_CUR));

            ASSERT_EQ(per_op, rs_fwrite(out.data() + target, size, per_op, f))
              << "size=" << size << ", per_op=" << per_op << ", op=" << op;

            offset = target + static_cast<rs_off_t>(size * per_op);
          }
        }

        ASSERT_EQ(0, rs_fclose(f));

        std::memset(in.data(), 0xcd, in.size());

        f = rs_fopen(path, "r");
        ASSERT_NE(f, nullptr);

        if (order == 0) {
          // Sequential reads.
          for (int op = 0; op < num_ops; ++op) {
            const size_t offset = static_cast<size_t>(op) * size * per_op;

            ASSERT_EQ(per_op, rs_fread(in.data() + offset, size, per_op, f))
              << "size=" << size << ", per_op=" << per_op << ", op=" << op;
          }
        } else {
          // Randomized reads.
          fread_fwrite_random_offsets(
            generation * 1146533039UL, num_ops, per_op, offsets.data());

          rs_off_t offset = 0;

          for (int op = 0; op < num_ops; ++op) {
            const rs_off_t target = static_cast<rs_off_t>(size) * offsets[op];

            ASSERT_EQ(0, rs_fseek(f, target - offset, SEEK_CUR));

            ASSERT_EQ(per_op, rs_fread(in.data() + target, size, per_op, f))
              << "size=" << size << ", per_op=" << per_op << ", op=" << op;

            offset = target + static_cast<rs_off_t>(size * per_op);
          }
        }

        ASSERT_EQ(0, rs_fclose(f));

        ASSERT_EQ(-1L,
                  fread_fwrite_check_buf(
                    0, generation, in.data(), FREAD_FWRITE_BUF_SIZE))
          << "size=" << size << ", order=" << order << ", per_op=" << per_op;

        ++generation;
      }
    }
  }

  ASSERT_EQ(0, unlink(path));
}

TEST(fread_fwrite, mixed)
{
  FreadFwriteBuffer out{};
  FreadFwriteBuffer in{};

  constexpr int REPEAT = 1000;

  // Deterministic PRNG, so failures can be reproduced.
  uint32_t random_state = 1;

  const auto next_random = [&random_state]() -> uint32_t {
    random_state = random_state * UINT32_C(1664525) + UINT32_C(1013904223);

    return random_state;
  };

  RS_FILE* f = rs_fopen(path, "w+");
  ASSERT_NE(f, nullptr);

  // Initialize the file with zeroes.
  ASSERT_EQ(FREAD_FWRITE_BUF_SIZE, rs_fwrite(out.data(), 1, out.size(), f));

  for (int generation = 0; generation < REPEAT; ++generation) {
    if (next_random() & 0x8) {
      // Randomized write.
      const size_t write_offset = next_random() % FREAD_FWRITE_BUF_SIZE;

      const size_t write_len =
        next_random() % (FREAD_FWRITE_BUF_SIZE - write_offset);

      fread_fwrite_fill_buf(write_offset,
                            static_cast<unsigned long>(generation),
                            out.data() + write_offset,
                            write_len);

      ASSERT_EQ(0, rs_fseek(f, static_cast<rs_off_t>(write_offset), SEEK_SET));

      ASSERT_EQ(write_len,
                rs_fwrite(out.data() + write_offset, 1, write_len, f))
        << "generation=" << generation;
    } else {
      // Randomized read.
      const size_t read_offset = next_random() % FREAD_FWRITE_BUF_SIZE;

      const size_t read_len =
        next_random() % (FREAD_FWRITE_BUF_SIZE - read_offset);

      ASSERT_EQ(0, rs_fseek(f, static_cast<rs_off_t>(read_offset), SEEK_SET));

      // Occasionally verify ungetc on the update stream.
      const bool test_ungetc = generation % 10 == 9;

      if (test_ungetc) {
        uint8_t c = 0;

        ASSERT_EQ(1u, rs_fread(&c, 1, 1, f));

        ASSERT_NE(-1, rs_ungetc(static_cast<uint8_t>(c + 1), f));
      }

      ASSERT_EQ(read_len, rs_fread(in.data() + read_offset, 1, read_len, f))
        << "generation=" << generation;

      for (size_t i = 0; i < read_len; ++i) {
        uint8_t expected = out[read_offset + i];

        if (test_ungetc && i == 0) {
          ++expected;
        }

        ASSERT_EQ(expected, in[read_offset + i])
          << "generation=" << generation << ", offset=" << read_offset + i;
      }
    }
  }

  ASSERT_EQ(0, rs_fclose(f));
  ASSERT_EQ(0, unlink(path));
}

TEST(clearerr, good)
{
  char buf[2048];
  RS_FILE* fp;

  fp = rs_fopen("/etc/passwd", "r");
  ASSERT_TRUE(fp);

  while (rs_feof(fp) == 0)
    (void)rs_fread(buf, sizeof(buf), 1, fp);

  ASSERT_NE(rs_feof(fp), 0);

  rs_errno = 0;
  rs_clearerr(fp);

  ASSERT_EQ(rs_errno, 0);
  ASSERT_EQ(rs_feof(fp), 0);
  ASSERT_NE(rs_fclose(fp), EOF);
}

TEST(clearerr, bad)
{
  RS_FILE* fp;

  fp = rs_fopen("/etc/passwd", "r");

  ASSERT_TRUE(fp);
  ASSERT_EQ(rs_fclose(fp), 0);

  rs_errno = 0;
  rs_clearerr(fp);

  ASSERT_EQ(rs_errno, 0);
}

TEST(feof, example)
{
  RS_FILE* fp = rs_fopen(path, "w+");
  ASSERT_TRUE(fp);
  ASSERT_FALSE(rs_feof(fp));

  ASSERT_EQ(EOF, rs_getc(fp));
  ASSERT_TRUE(rs_feof(fp));
  ASSERT_FALSE(rs_ferror(fp));

  ASSERT_EQ(0, rs_fclose(fp));
  ASSERT_EQ(unlink(path), 0);
}

TEST(ferror, example)
{
  RS_FILE* fp = rs_fopen("/dev/null", "r");
  ASSERT_TRUE(fp);
  ASSERT_FALSE(rs_ferror(fp));

  rs_fprintf(fp, "Hello, world");
  ASSERT_TRUE(rs_ferror(fp));
  ASSERT_EQ(0, rs_fclose(fp));
}

TEST(fgetc, example)
{
  constexpr char CONTENT[] = "123456789";
  constexpr size_t WRITE_SIZE = sizeof(CONTENT) - 1;

  {
    RS_FILE* file = rs_fopen(path, "w");
    ASSERT_FALSE(file == nullptr);

    ASSERT_EQ(rs_fwrite(CONTENT, 1, WRITE_SIZE, file), WRITE_SIZE);

    ASSERT_EQ(rs_fgetc(file), EOF);
    ASSERT_EQ(rs_errno, EBADF);

    ASSERT_EQ(rs_feof(file), 0);
    ASSERT_NE(rs_ferror(file), 0);

    ASSERT_EQ(0, rs_fclose(file));
  }

  {
    RS_FILE* file = rs_fopen(path, "r");
    ASSERT_FALSE(file == nullptr);

    for (size_t i = 0; i < WRITE_SIZE; ++i) {
      ASSERT_EQ(rs_fgetc(file), int('1' + i));
    }

    ASSERT_EQ(rs_fgetc(file), EOF);
    ASSERT_NE(rs_feof(file), 0);
    ASSERT_EQ(rs_ferror(file), 0);

    ASSERT_EQ(0, rs_fclose(file));
  }

  ASSERT_EQ(unlink(path), 0);
}

TEST(fgets, example)
{
  char buff[8];
  char* output;

  {
    RS_FILE* file = rs_fopen(path, "w");
    ASSERT_FALSE(file == nullptr);

    constexpr char CONTENT[] = "123456789\n"
                               "1234567\n"
                               "123456\n"
                               "1";
    constexpr size_t WRITE_SIZE = sizeof(CONTENT) - 1;

    ASSERT_EQ(rs_fwrite(CONTENT, 1, WRITE_SIZE, file), WRITE_SIZE);

    ASSERT_EQ(rs_fgets(buff, 8, file), static_cast<char*>(nullptr));
    ASSERT_ERRNO_EQ(EBADF);

    ASSERT_EQ(rs_feof(file), 0);
    ASSERT_NE(rs_ferror(file), 0);

    ASSERT_EQ(0, rs_fclose(file));
  }

  rs_errno = 0;

  {
    RS_FILE* file = rs_fopen(path, "r");
    ASSERT_FALSE(file == nullptr);

    output = rs_fgets(buff, 1, file);
    ASSERT_TRUE(output == buff);
    ASSERT_EQ(buff[0], '\0');
    ASSERT_ERRNO_SUCCESS();

    output = rs_fgets(buff, 0, file);
    ASSERT_TRUE(output == nullptr);
    ASSERT_ERRNO_EQ(EINVAL);

    rs_errno = 0;

    const char* output_arr[] = {
      "1234567", "89\n", "1234567", "\n", "123456\n", "1",
    };

    constexpr size_t ARR_SIZE = sizeof(output_arr) / sizeof(char*);

    for (size_t i = 0; i < ARR_SIZE; ++i) {
      output = rs_fgets(buff, 8, file);

      ASSERT_TRUE(output == buff);
      ASSERT_EQ(rs_ferror(file), 0);

      EXPECT_STREQ(buff, output_arr[i]);
    }

    ASSERT_NE(rs_feof(file), 0);
    ASSERT_EQ(rs_ferror(file), 0);
    ASSERT_ERRNO_SUCCESS();

    output = rs_fgets(buff, 8, file);
    ASSERT_TRUE(output == nullptr);
    ASSERT_NE(rs_feof(file), 0);
    ASSERT_ERRNO_SUCCESS();

    ASSERT_EQ(0, rs_fclose(file));
  }

  ASSERT_EQ(unlink(path), 0);
}

TEST(ungetc, example)
{
  RS_FILE* file = rs_fopen(path, "w");
  ASSERT_FALSE(file == nullptr);

  constexpr char CONTENT[] = "abcdef";
  constexpr size_t CONTENT_SIZE = sizeof(CONTENT);
  ASSERT_EQ(CONTENT_SIZE, rs_fwrite(CONTENT, 1, CONTENT_SIZE, file));

  ASSERT_EQ(EOF, rs_ungetc('1', file));
  ASSERT_EQ(0, rs_fclose(file));

  file = rs_fopen(path, "r+");
  ASSERT_FALSE(file == nullptr);

  ASSERT_EQ(EOF, rs_ungetc(EOF, file));
  char c;
  ASSERT_EQ(rs_fread(&c, 1, 1, file), size_t(1));
  ASSERT_EQ(c, CONTENT[0]);
  ASSERT_EQ(rs_ungetc(int(c), file), int(c));

  char data[CONTENT_SIZE];
  ASSERT_EQ(CONTENT_SIZE, rs_fread(data, 1, CONTENT_SIZE, file));
  ASSERT_STREQ(CONTENT, data);

  ASSERT_EQ(0, rs_fseek(file, 0, SEEK_SET));

  int unget_char = 'z';
  ASSERT_EQ(unget_char, rs_ungetc(unget_char, file));
  ASSERT_EQ(EOF, rs_ungetc(unget_char, file));

  char new_data[CONTENT_SIZE + 1];
  ASSERT_EQ(CONTENT_SIZE + 1, rs_fread(new_data, 1, CONTENT_SIZE + 1, file));
  ASSERT_STREQ("zabcdef", new_data);

  ASSERT_EQ(size_t(1), rs_fwrite("x", 1, 1, file));
  ASSERT_EQ(EOF, rs_ungetc('1', file));

  ASSERT_EQ(0, rs_fclose(file));

  ASSERT_EQ(unlink(path), 0);
}

TEST(ungetc, success)
{
  RS_FILE* fp = rs_fopen(path, "w+");
  ASSERT_TRUE(fp);
  ASSERT_EQ('a', rs_ungetc('a', fp));
  ASSERT_EQ('a', rs_getc(fp));
  ASSERT_EQ(EOF, rs_getc(fp));
  ASSERT_EQ(0, rs_fclose(fp));
  ASSERT_EQ(unlink(path), 0);
}

TEST(fputc, out)
{
  int result;

  constexpr char simple[] = "A simple string written to stdout\n";
  for (const char& c : simple) {
    if (!c)
      break;
    result = rs_putchar(c);
    EXPECT_EQ(result, static_cast<int>(static_cast<unsigned char>(c)));
  }

  constexpr char more[] = "A simple string written to stderr\n";
  for (const char& c : more) {
    if (!c)
      break;
    result = rs_fputc(c, reinterpret_cast<RS_FILE*>(rs_stderr));
    EXPECT_GE(result, 0);
  }
}

TEST(fputc, returns_unsigned_byte)
{
  EXPECT_EQ(rs_fputc(0xff, reinterpret_cast<RS_FILE*>(rs_stderr)), 0xff);
}

TEST(fputs, example)
{
  int result;

  constexpr char simple[] = "A simple string written to stdout\n";
  result = rs_fputs(simple, reinterpret_cast<RS_FILE*>(rs_stdout));
  EXPECT_GE(result, 0);

  constexpr char more[] = "A simple string written to stderr\n";
  result = rs_fputs(more, reinterpret_cast<RS_FILE*>(rs_stderr));
  EXPECT_GE(result, 0);
}

TEST(putw_getw, example)
{
  constexpr int R = INT_MAX - 42;

  {
    RS_FILE* f = rs_fopen(path, "w+");
    ASSERT_TRUE(f);

    ASSERT_EQ(rs_putw(R, f), 0);
    ASSERT_EQ(rs_fclose(f), 0);
  }

  {
    RS_FILE* f = rs_fopen(path, "r");
    ASSERT_TRUE(f);

    ASSERT_EQ(rs_getw(f), R);
    ASSERT_EQ(rs_fclose(f), 0);
  }

  ASSERT_EQ(unlink(path), 0);
}

TEST(fscanf, example)
{
  RS_FILE* file = rs_fopen(path, "w");
  ASSERT_FALSE(file == nullptr);

  constexpr char sample_contents[] =
    "fe80000000000000adaf264669baa4c7 02 40 20 80     ens4\n"
    "00000000000000000000000000000001 01 80 10 80       lo\n";
  constexpr char entry_format[] =
    "%4s%4s%4s%4s%4s%4s%4s%4s %08x %02x %02x %02x %20s\n";

  ASSERT_EQ(sizeof(sample_contents) - 1,
            rs_fwrite(sample_contents, 1, sizeof(sample_contents) - 1, file));
  ASSERT_EQ(0, rs_fclose(file));

  file = rs_fopen(path, "r");
  ASSERT_FALSE(file == nullptr);

  char addr6p[8][5];
  int if_idx, prefix, scope, dad_status;
  char devname[21];

  int ret = rs_fscanf(file,
                      entry_format,
                      addr6p[0],
                      addr6p[1],
                      addr6p[2],
                      addr6p[3],
                      addr6p[4],
                      addr6p[5],
                      addr6p[6],
                      addr6p[7],
                      &if_idx,
                      &prefix,
                      &scope,
                      &dad_status,
                      devname);
  ASSERT_EQ(ret, 13);
  EXPECT_STREQ(addr6p[0], "fe80");
  EXPECT_STREQ(addr6p[1], "0000");
  EXPECT_STREQ(addr6p[2], "0000");
  EXPECT_STREQ(addr6p[3], "0000");
  EXPECT_STREQ(addr6p[4], "adaf");
  EXPECT_STREQ(addr6p[5], "2646");
  EXPECT_STREQ(addr6p[6], "69ba");
  EXPECT_STREQ(addr6p[7], "a4c7");
  EXPECT_EQ(if_idx, 2);
  EXPECT_EQ(prefix, 64);
  EXPECT_EQ(scope, 32);
  EXPECT_EQ(dad_status, 128);
  EXPECT_STREQ(devname, "ens4");

  ret = rs_fscanf(file,
                  entry_format,
                  addr6p[0],
                  addr6p[1],
                  addr6p[2],
                  addr6p[3],
                  addr6p[4],
                  addr6p[5],
                  addr6p[6],
                  addr6p[7],
                  &if_idx,
                  &prefix,
                  &scope,
                  &dad_status,
                  devname);
  ASSERT_EQ(ret, 13);
  for (int i = 0; i < 7; i++)
    EXPECT_STREQ(addr6p[i], "0000");
  EXPECT_STREQ(addr6p[7], "0001");
  EXPECT_EQ(if_idx, 1);
  EXPECT_EQ(prefix, 128);
  EXPECT_EQ(scope, 16);
  EXPECT_EQ(dad_status, 128);
  EXPECT_STREQ(devname, "lo");

  ret = rs_fscanf(file,
                  entry_format,
                  addr6p[0],
                  addr6p[1],
                  addr6p[2],
                  addr6p[3],
                  addr6p[4],
                  addr6p[5],
                  addr6p[6],
                  addr6p[7],
                  &if_idx,
                  &prefix,
                  &scope,
                  &dad_status,
                  devname);
  EXPECT_EQ(ret, EOF);
  EXPECT_NE(rs_feof(file), 0);
  EXPECT_EQ(rs_ferror(file), 0);

  ASSERT_EQ(rs_fclose(file), 0);

  ASSERT_EQ(unlink(path), 0);
}

TEST(fprintf, example)
{
  RS_FILE* file = rs_fopen(path, "w");
  ASSERT_FALSE(file == nullptr);

  int written;

  constexpr char simple[] = "A simple string with no conversions.\n";
  written = rs_fprintf(file, simple);
  EXPECT_EQ(written, 37);

  constexpr char numbers[] = "1234567890\n";
  written = rs_fprintf(file, "%s", numbers);
  EXPECT_EQ(written, 11);

  constexpr char format_more[] = "%s and more\n";
  constexpr char short_numbers[] = "1234";
  written = rs_fprintf(file, format_more, short_numbers);
  EXPECT_EQ(written, 14);

  ASSERT_EQ(0, rs_fclose(file));

  file = rs_fopen(path, "r");
  ASSERT_FALSE(file == nullptr);

  char data[50];
  ASSERT_EQ(rs_fread(data, 1, sizeof(simple) - 1, file), sizeof(simple) - 1);
  data[sizeof(simple) - 1] = '\0';
  ASSERT_STREQ(data, simple);
  ASSERT_EQ(rs_fread(data, 1, sizeof(numbers) - 1, file), sizeof(numbers) - 1);
  data[sizeof(numbers) - 1] = '\0';
  ASSERT_STREQ(data, numbers);
  ASSERT_EQ(
    rs_fread(data, 1, sizeof(format_more) + sizeof(short_numbers) - 4, file),
    sizeof(format_more) + sizeof(short_numbers) - 4);
  data[sizeof(format_more) + sizeof(short_numbers) - 4] = '\0';
  ASSERT_STREQ(data, "1234 and more\n");

  ASSERT_EQ(rs_ferror(file), 0);

  written = rs_fprintf(file, "Writing to a read only file should fail.");
  EXPECT_LT(written, 0);
  ASSERT_ERRNO_FAILURE();

  ASSERT_EQ(rs_fclose(file), 0);

  ASSERT_EQ(unlink(path), 0);
}
