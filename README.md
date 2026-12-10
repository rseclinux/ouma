# ouma

A slow-burn, bone-chilling, spine-tingling, genre-redefining hardened libc implementation for [GNU/Linux](https://www.gnu.org/gnu/gnu-linux-faq.html#linuxalone) operating systems. Join conversation on: [Discord](https://discord.gg/yWxxxKv7EM)

## Why writing one from scratch?
There are sure lots of userspace ISO/IEC 9899 and IEEE 1003.1 implementations for GNU/Linux such as [glibc](https://www.gnu.org/software/libc/) or [musl libc](https://musl.libc.org/). However, they're not the best fit for people who are creating hardened environments (such as servers, network appliances, hardened desktops, containers...). Why? For example glibc takes lot of time to adapt new hardening features or they do not implement it at all, has big and hard to audit code that increases attack surface, and has a history of severe security holes and vulnerabilities. On the other hand, musl libc is worse than glibc: it [implements basic features badly](https://git.musl-libc.org/cgit/musl/tree/src/unistd/getlogin.c), [makes heavy use of VLA](https://git.musl-libc.org/cgit/musl/tree/src/stdio/vfprintf.c?id=f21a96538f78fa8e2040831b4209b35f2fb581da#n189) [(which is its own cave of worms)](https://jorenar.com/vla-pitfalls), [lacks hardening for atexit and setjmp/longjmp](https://www.dustri.org/b/security-features-of-musl.html) (through glibc isn't always better in that regard), [makes it hard to be detected](https://news.ycombinator.com/item?id=22692344), and [has headers that collide with Linux uapi headers and lack standard POSIX functions on purpose](https://news.ycombinator.com/item?id=22693015). However, those issues are just the tip of the iceberg: none of them have support for LLVM CFI, Cross-DSO CFI, or Safestack. Patching glibc or musl against them would result in ABI breakage, so it's better to define our own ABI regardless. And what's the state of [relibc](https://gitlab.redox-os.org/redox-os/relibc)? Well... [it's awful](https://gist.github.com/keepitupkitty/43effb8c8fadecf2101b6c0fc4de8790). They have also been using many unsafe methods when they could have avoided that.

## Why Rust?
We could of course write this in C or C++, Rust is more explicit about usage of unsafe semantics such as pointer arithmetic, pointer dereferencing, usage of assembly, usage of methods that may give incorrect result, monadic error handling and much much more!
ouma utilizes such semantics, makes code to use safe `slice` types, using monadic error handling for correct C FFI interop and handling errors appropriately, minimizes use of raw pointers and pointer arithmetic (in practice ouma uses unsafe for converting pointers to slices, assembly, raw pointer arithmetic in C string routines such as `strlen`, usage of platform-specific implementations such as extraction of `long double` bytes from va_list, va_list manipulation, mutating global variables such as `errno`, `optarg`).
Another nice feature of Rust is it's standard library, the `core` crate is rich, it has good portion of data structures, methods, containers which eases the development and helping preserving correctness of libc overall. And don't let me begin with the notorious borrow checker and explicit lifetime declarations.

## Why LGPLv3?
Lots of userspace libc implementations have been using permissive licenses such as MIT that allow to keep modifications in private, abusing copyright, parasitizing on free and libre software, [locking down consumer devices using free and libre software](https://en.wikipedia.org/wiki/Tivoization). GPLv3, LGPLv3 and AGPLv3 have been created to fight such cases and keep free software to be free as freedom and not as free as beer in the bar. rsec GNU/Linux-libre opposes any usage of it's components in proprietary software, locked down hardware that restrict user's freedom, "AI"/LLM training without attribution.

## The state of the project
As of December 10th, 2026, ouma has full locale support, has full implementation of printf, scanf, strfmon routines. ouma features modern password hashing stack
that includes argon2, yescrypt, pbkdf2 and classic sha256/512. ouma has high perfomance implementations of printf float format, strtod, qsort, strstr which
are done using safe Rust. ouma got landed support for timezones and clock conversions such as localtime, mktime and GMT-only versions such as gmtime and timegm,
all timezones are built-in libc, no file loading is needed. ouma has miscellaneous routines, such as hsearch, tsearch, basename, dirname, assert. Finally, ouma
can be built with LTO, intstrumented with Control Flow Integrity and run with said sanitizer.

## Building ouma
To build ouma you need:
 - rustc >= 1.100
 - rust-src component installed

 The basic build command is:
 ```
 cargo build --target [your Linux target]
 ```

 The basic build command for non-dev version is:
 ```
 cargo build --target [your Linux target] --release
 ```
 
 ouma has rich testing suite, to run it you need Google Test installed.
 To build and run test suite, use the following:
 ```
 c++ -std=c++23 -Itests tests/*.cc -lgtest -lgtest_main target/[your build target]/[build profile]/libc.a -o target/run_tests
./target/run_tests
 ```

# Generating C header
For now ouma does not have headers, this showstopper will be fixed shortly, but for now you have to use the following:
```
cbindgen --lang=c --crate ouma --output ouma.h
```
**IMPORTANT NOTE:** the `rs_` prefix is temporary and it will be removed in newer releases.

## How can I help rsec GNU+Linux's ouma?
You can either contribute code to the project or make a small donation to the [main developer](mailto:theexanori@gmail.com)

USDT TRC-20 address:
```
TYkhDUVRxnre7HK7SxmvwoFBwZeps8hdGr
```

BTC address:
```
bc1qff6q95z5y7hheq768f4624ugr4xvn2xmddpa6v
```

ETH address:
```
0x24CBbc77eAF6c7AA57a893e846cfA0e6DbFd109B
```
