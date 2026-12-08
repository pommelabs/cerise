/* cerise: <limits.h>. clang's own <limits.h> supplies the C limits and
   includes this one first for the POSIX and platform limits. */
#ifndef _CERISE_LIMITS_H_
#define _CERISE_LIMITS_H_
#include <sys/syslimits.h>

#define MB_LEN_MAX 6
#define CHAR_BIT 8
#define SCHAR_MAX 127
#define SCHAR_MIN (-128)
#define UCHAR_MAX 255
#define CHAR_MAX 127
#define CHAR_MIN (-128)
#define USHRT_MAX 65535
#define SHRT_MAX 32767
#define SHRT_MIN (-32768)
#define UINT_MAX 0xffffffffU
#define INT_MAX 2147483647
#define INT_MIN (-2147483647 - 1)
#if __LP64__
#define ULONG_MAX 0xffffffffffffffffUL
#define LONG_MAX 0x7fffffffffffffffL
#define LONG_MIN (-0x7fffffffffffffffL - 1)
#define LONG_BIT 64
#else
#define ULONG_MAX 0xffffffffUL
#define LONG_MAX 2147483647L
#define LONG_MIN (-2147483647L - 1)
#define LONG_BIT 32
#endif
#define ULLONG_MAX 0xffffffffffffffffULL
#define LLONG_MAX 0x7fffffffffffffffLL
#define LLONG_MIN (-0x7fffffffffffffffLL - 1)
#define SSIZE_MAX LONG_MAX
#define WORD_BIT 32
#define SIZE_T_MAX ULONG_MAX
#define UQUAD_MAX ULLONG_MAX
#define QUAD_MAX LLONG_MAX
#define QUAD_MIN LLONG_MIN
#define OFF_MIN LLONG_MIN
#define OFF_MAX LLONG_MAX

#define _POSIX_ARG_MAX 0x1000
#define _POSIX_PATH_MAX 0x100
#define _POSIX_NAME_MAX 14
#define _POSIX_OPEN_MAX 20
#define _POSIX_PIPE_BUF 0x200
#define _POSIX_SSIZE_MAX 32767
#define _POSIX_HOST_NAME_MAX 255
#define _POSIX_LOGIN_NAME_MAX 9
#define _POSIX_SYMLOOP_MAX 8
#define _POSIX_TZNAME_MAX 6
#define _POSIX_TTY_NAME_MAX 9
#define _POSIX_THREAD_KEYS_MAX 128
#define _POSIX_THREAD_THREADS_MAX 64
#define _POSIX_THREAD_DESTRUCTOR_ITERATIONS 4
#define _XOPEN_IOV_MAX 16
#define _XOPEN_NAME_MAX 255
#define _XOPEN_PATH_MAX 0x400
#define PTHREAD_KEYS_MAX 0x200
#define PTHREAD_DESTRUCTOR_ITERATIONS 4
#define NL_ARGMAX 9
#define NL_LANGMAX 14
#define NL_MSGMAX 32767
#define NL_NMAX 1
#define NL_SETMAX 255
#define NL_TEXTMAX 0x800
#define PASS_MAX 128
#define TMP_MAX 0x1269ae40
#if defined(__arm64__)
#define PTHREAD_STACK_MIN 16384
#else
#define PTHREAD_STACK_MIN 8192
#endif
#endif
