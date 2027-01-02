#include <gmock/gmock.h>

typedef struct __oumainternal_FILE RS_FILE;

extern "C"
{
  int* rs___errno_location(void);
  void* rs_malloc(size_t size);
  void* rs_aligned_alloc(size_t alignment, size_t size);
  void* rs_calloc(size_t n, size_t size);
  void* rs_realloc(void* ptr, size_t new_size);
  void* rs_reallocarray(void* ptr, size_t nelem, size_t size);
  void rs_free(void* ptr);
  void rs_free_sized(void* ptr, size_t size);
  void rs_free_aligned_sized(void* ptr, size_t align, size_t size);
  int rs_setenv(const char*, const char*, int);
  int rs_clearenv(void);
  char* rs_getenv(const char*);
}

#define rs_errno (*rs___errno_location())
#define nitems(a) (sizeof(a) / sizeof(a[0]))

#define ASSERT_ERRNO_SUCCESS()                                                 \
  do {                                                                         \
    ASSERT_EQ(rs_errno, 0);                                                    \
  } while (0)
#define ASSERT_ERRNO_FAILURE()                                                 \
  do {                                                                         \
    ASSERT_NE(rs_errno, 0);                                                    \
  } while (0)
#define ASSERT_ERRNO_EQ(e)                                                     \
  do {                                                                         \
    ASSERT_EQ(rs_errno, e);                                                    \
  } while (0)
#define ASSERT_ERRNO_NE(e)                                                     \
  do {                                                                         \
    ASSERT_NE(rs_errno, e);                                                    \
  } while (0)
