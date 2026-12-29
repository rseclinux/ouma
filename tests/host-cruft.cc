#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <sys/stat.h>

extern "C" int64_t
size_from_fd(int fd)
{
  struct stat st;
  if (fstat(fd, &st) == -1) {
    return -1;
  }
  return st.st_blksize;
}

extern "C" int
get_host_errno()
{
  return errno;
}

extern "C" int
get_oflags_from_string(const char* s)
{
  int oflags;
  switch (*s++) {
    case 'r':
      oflags = O_RDONLY;
      break;
    case 'w':
      oflags = O_WRONLY | O_CREAT | O_TRUNC;
      break;
    case 'a':
      oflags = O_WRONLY | O_CREAT | O_APPEND;
      break;
    default:
      return 0;
  }
  if (*s == 'b')
    ++s;
  if (*s == '+') {
    oflags |= O_RDWR;
    ++s;
  }
  if (*s == 'b')
    ++s;
  if (*s == 'x') {
    oflags |= O_EXCL;
    ++s;
  }
  if (*s == 'e') {
    oflags |= O_CLOEXEC;
    ++s;
  }
  if (*s != '\0')
    return 0;
  return oflags;
}
