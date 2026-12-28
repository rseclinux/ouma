#include "common.h"
#include "common_locale.h"
#include "common_mbstate.h"

#include <cstdint>

typedef int64_t rs_off_t;

typedef struct
{
  ouma_mbstate_t ps;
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

  // int rs_fwide(RS_FILE* stream, int mode);
  //  wint_t rs_fputwc(wchar_t ch, RS_FILE* stream);
  //  wint_t rs_fputwc_unlocked(wchar_t, RS_FILE*);
  //  int rs_fputws(const wchar_t* str, RS_FILE* stream);
  //  int rs_fputws_unlocked(const wchar_t* str, RS_FILE* stream);
  // wint_t rs_fgetwc(RS_FILE* stream);
  // wint_t rs_fgetwc_unlocked(RS_FILE*);
  // wchar_t* rs_fgetws(wchar_t* str, int count, RS_FILE* stream);
  // wchar_t* rs_fgetws_unlocked(wchar_t* str, int count, RS_FILE* stream);
  // wint_t rs_ungetwc(wint_t ch, RS_FILE* stream);
  // wint_t rs_ungetwc_unlocked(wint_t ch, RS_FILE* stream);
#if 0
  wchar_t* rs_fgetwln(RS_FILE* stream, size_t* len);
  ssize_t rs_getwdelim(wchar_t** lineptr,
                       size_t* n,
                       wint_t delimiter,
                       RS_FILE* stream);
  RS_FILE* rs_open_wmemstream(wchar_t** ptr, size_t* sizeloc);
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
