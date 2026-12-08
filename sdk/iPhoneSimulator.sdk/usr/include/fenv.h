/* cerise: <fenv.h> (C17 7.6). Layouts and bits are per architecture. */
#ifndef _CERISE_FENV_H_
#define _CERISE_FENV_H_
#include <sys/cdefs.h>

#if defined(__arm64__) || defined(__aarch64__)
typedef struct {
	unsigned long long __fpsr;
	unsigned long long __fpcr;
} fenv_t;
typedef unsigned short fexcept_t;
#define FE_INEXACT 0x0010
#define FE_UNDERFLOW 0x0008
#define FE_OVERFLOW 0x0004
#define FE_DIVBYZERO 0x0002
#define FE_INVALID 0x0001
#define FE_FLUSHTOZERO 0x0080
#define FE_ALL_EXCEPT 0x009f
#define FE_TONEAREST 0x00000000
#define FE_UPWARD 0x00400000
#define FE_DOWNWARD 0x00800000
#define FE_TOWARDZERO 0x00c00000
#elif defined(__arm__)
/* The VFP FPSCR: the same exception and rounding bits as arm64's FPSR and
   FPCR, in one register. */
typedef struct {
	unsigned int __fpscr;
	unsigned int __reserved0;
	unsigned int __reserved1;
	unsigned int __reserved2;
} fenv_t;
typedef unsigned short fexcept_t;
#define FE_INEXACT 0x0010
#define FE_UNDERFLOW 0x0008
#define FE_OVERFLOW 0x0004
#define FE_DIVBYZERO 0x0002
#define FE_INVALID 0x0001
#define FE_FLUSHTOZERO 0x0080
#define FE_ALL_EXCEPT 0x009f
#define FE_TONEAREST 0x00000000
#define FE_UPWARD 0x00400000
#define FE_DOWNWARD 0x00800000
#define FE_TOWARDZERO 0x00c00000
#else
typedef struct {
	unsigned short __control;
	unsigned short __status;
	unsigned int __mxcsr;
	char __reserved[8];
} fenv_t;
typedef unsigned short fexcept_t;
#define FE_INEXACT 0x0020
#define FE_UNDERFLOW 0x0010
#define FE_OVERFLOW 0x0008
#define FE_DIVBYZERO 0x0004
#define FE_INVALID 0x0001
#define FE_DENORMALOPERAND 0x0002
#define FE_ALL_EXCEPT 0x003f
#define FE_TONEAREST 0x0000
#define FE_DOWNWARD 0x0400
#define FE_UPWARD 0x0800
#define FE_TOWARDZERO 0x0c00
#endif

__BEGIN_DECLS
extern const fenv_t _FE_DFL_ENV;
int feclearexcept(int);
int fegetexceptflag(fexcept_t *, int);
int feraiseexcept(int);
int fesetexceptflag(const fexcept_t *, int);
int fetestexcept(int);
int fegetround(void);
int fesetround(int);
int fegetenv(fenv_t *);
int feholdexcept(fenv_t *);
int fesetenv(const fenv_t *);
int feupdateenv(const fenv_t *);
__END_DECLS
#define FE_DFL_ENV (&_FE_DFL_ENV)
#endif
