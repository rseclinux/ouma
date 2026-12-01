#include "common.h"

extern "C"
{
  char* rs___xpg_basename(char*);
  char* rs_dirname(char*);
}

TEST(basename, null)
{
  ASSERT_STREQ(".", rs___xpg_basename(NULL));
}

TEST(basename, example)
{
#define EXAMPLE(in, out)                                                       \
  {                                                                            \
    char inbuf[] = in;                                                         \
    ASSERT_STREQ(out, rs___xpg_basename(inbuf));                               \
  }
  EXAMPLE("", ".");
  EXAMPLE("foo/", "foo");
  EXAMPLE("//foo//", "foo");

  EXAMPLE("/usr/lib", "lib");
  EXAMPLE("/usr/", "usr");
  EXAMPLE("/", "/");
  EXAMPLE("///", "/");
  EXAMPLE("//usr//lib//", "lib");
#undef EXAMPLE
}

TEST(dirname, null)
{
  ASSERT_STREQ(".", rs_dirname(NULL));
}

TEST(dirname, example)
{
#define EXAMPLE(in, out)                                                       \
  {                                                                            \
    char inbuf[] = in;                                                         \
    ASSERT_STREQ(out, rs_dirname(inbuf));                                      \
  }
  EXAMPLE("///", "/");
  EXAMPLE("/usr//lib//", "/usr");

  EXAMPLE("/usr/lib", "/usr");
  EXAMPLE("/usr/", "/");
  EXAMPLE("usr", ".");
  EXAMPLE("/", "/");
  EXAMPLE(".", ".");
  EXAMPLE("..", ".");
  EXAMPLE("//foo", "/");
#undef EXAMPLE
}
