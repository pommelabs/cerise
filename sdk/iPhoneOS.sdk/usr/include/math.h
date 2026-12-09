/* cerise: <math.h> (C17 7.12). */
#ifndef _CERISE_MATH_H_
#define _CERISE_MATH_H_
#include <sys/cdefs.h>

typedef float float_t;
typedef double double_t;

#define HUGE_VAL __builtin_huge_val()
#define HUGE_VALF __builtin_huge_valf()
#define HUGE_VALL __builtin_huge_vall()
#define INFINITY __builtin_inff()
#define NAN __builtin_nanf("0x7fc00000")
#define HUGE MAXFLOAT
#define MAXFLOAT 0x1.fffffep+127f

#define FP_NAN 1
#define FP_INFINITE 2
#define FP_ZERO 3
#define FP_NORMAL 4
#define FP_SUBNORMAL 5
#define FP_SUPERNORMAL 6
#define FP_ILOGB0 (-2147483647 - 1)
#define FP_ILOGBNAN (-2147483647 - 1)
#define MATH_ERRNO 1
#define MATH_ERREXCEPT 2
#define math_errhandling (__math_errhandling())
#if defined(__arm64__) || defined(__aarch64__)
#define FP_FAST_FMA 1
#define FP_FAST_FMAF 1
#define FP_FAST_FMAL 1
#endif

__BEGIN_DECLS
int __math_errhandling(void);
int __fpclassifyf(float);
int __fpclassifyd(double);
int __fpclassifyl(long double);
__END_DECLS

#define fpclassify(x) \
	(sizeof(x) == sizeof(float) ? __fpclassifyf((float)(x)) : \
	 sizeof(x) == sizeof(double) ? __fpclassifyd((double)(x)) : __fpclassifyl((long double)(x)))
/* Like fpclassify, these take any real type: an integer or enum argument is
   converted to the floating type of its size, as on iOS, where code such as
   React Native's passes NSTextAlignment to isnan. */
#define __cerise_fp_generic(fn, x) \
	(sizeof(x) == sizeof(float) ? fn((float)(x)) : \
	 sizeof(x) == sizeof(double) ? fn((double)(x)) : fn((long double)(x)))
#define isnormal(x) __cerise_fp_generic(__builtin_isnormal, x)
#define isfinite(x) __cerise_fp_generic(__builtin_isfinite, x)
#define isinf(x) __cerise_fp_generic(__builtin_isinf_sign, x)
#define isnan(x) __cerise_fp_generic(__builtin_isnan, x)
#define signbit(x) __cerise_fp_generic(__builtin_signbit, x)
#define isgreater(x, y) __builtin_isgreater((x), (y))
#define isgreaterequal(x, y) __builtin_isgreaterequal((x), (y))
#define isless(x, y) __builtin_isless((x), (y))
#define islessequal(x, y) __builtin_islessequal((x), (y))
#define islessgreater(x, y) __builtin_islessgreater((x), (y))
#define isunordered(x, y) __builtin_isunordered((x), (y))

#define M_E 2.71828182845904523536028747135266250
#define M_LOG2E 1.44269504088896340735992468100189214
#define M_LOG10E 0.434294481903251827651128918916605082
#define M_LN2 0.693147180559945309417232121458176568
#define M_LN10 2.30258509299404568401799145468436421
#define M_PI 3.14159265358979323846264338327950288
#define M_PI_2 1.57079632679489661923132169163975144
#define M_PI_4 0.785398163397448309615660845819875721
#define M_1_PI 0.318309886183790671537767526745028724
#define M_2_PI 0.636619772367581343075535053490057448
#define M_2_SQRTPI 1.12837916709551257389615890312154517
#define M_SQRT2 1.41421356237309504880168872420969808
#define M_SQRT1_2 0.707106781186547524400844362104849039

__BEGIN_DECLS
float acosf(float);
double acos(double);
long double acosl(long double);
float asinf(float);
double asin(double);
long double asinl(long double);
float atanf(float);
double atan(double);
long double atanl(long double);
float cosf(float);
double cos(double);
long double cosl(long double);
float sinf(float);
double sin(double);
long double sinl(long double);
float tanf(float);
double tan(double);
long double tanl(long double);
float acoshf(float);
double acosh(double);
long double acoshl(long double);
float asinhf(float);
double asinh(double);
long double asinhl(long double);
float atanhf(float);
double atanh(double);
long double atanhl(long double);
float coshf(float);
double cosh(double);
long double coshl(long double);
float sinhf(float);
double sinh(double);
long double sinhl(long double);
float tanhf(float);
double tanh(double);
long double tanhl(long double);
float expf(float);
double exp(double);
long double expl(long double);
float exp2f(float);
double exp2(double);
long double exp2l(long double);
float expm1f(float);
double expm1(double);
long double expm1l(long double);
float logf(float);
double log(double);
long double logl(long double);
float log10f(float);
double log10(double);
long double log10l(long double);
float log2f(float);
double log2(double);
long double log2l(long double);
float log1pf(float);
double log1p(double);
long double log1pl(long double);
float logbf(float);
double logb(double);
long double logbl(long double);
float fabsf(float);
double fabs(double);
long double fabsl(long double);
float cbrtf(float);
double cbrt(double);
long double cbrtl(long double);
float sqrtf(float);
double sqrt(double);
long double sqrtl(long double);
float erff(float);
double erf(double);
long double erfl(long double);
float erfcf(float);
double erfc(double);
long double erfcl(long double);
float lgammaf(float);
double lgamma(double);
long double lgammal(long double);
float tgammaf(float);
double tgamma(double);
long double tgammal(long double);
float ceilf(float);
double ceil(double);
long double ceill(long double);
float floorf(float);
double floor(double);
long double floorl(long double);
float nearbyintf(float);
double nearbyint(double);
long double nearbyintl(long double);
float rintf(float);
double rint(double);
long double rintl(long double);
float roundf(float);
double round(double);
long double roundl(long double);
float truncf(float);
double trunc(double);
long double truncl(long double);
float atan2f(float, float);
double atan2(double, double);
long double atan2l(long double, long double);
float powf(float, float);
double pow(double, double);
long double powl(long double, long double);
float fmodf(float, float);
double fmod(double, double);
long double fmodl(long double, long double);
float remainderf(float, float);
double remainder(double, double);
long double remainderl(long double, long double);
float copysignf(float, float);
double copysign(double, double);
long double copysignl(long double, long double);
float nextafterf(float, float);
double nextafter(double, double);
long double nextafterl(long double, long double);
float fdimf(float, float);
double fdim(double, double);
long double fdiml(long double, long double);
float fmaxf(float, float);
double fmax(double, double);
long double fmaxl(long double, long double);
float fminf(float, float);
double fmin(double, double);
long double fminl(long double, long double);
float hypotf(float, float);
double hypot(double, double);
long double hypotl(long double, long double);
float frexpf(float, int *);
int ilogbf(float);
float ldexpf(float, int);
float modff(float, float *);
float scalbnf(float, int);
float scalblnf(float, long);
long lrintf(float);
long long llrintf(float);
long lroundf(float);
long long llroundf(float);
float remquof(float, float, int *);
float nexttowardf(float, long double);
float fmaf(float, float, float);
float nanf(const char *);
double frexp(double, int *);
int ilogb(double);
double ldexp(double, int);
double modf(double, double *);
double scalbn(double, int);
double scalbln(double, long);
long lrint(double);
long long llrint(double);
long lround(double);
long long llround(double);
double remquo(double, double, int *);
double nexttoward(double, long double);
double fma(double, double, double);
double nan(const char *);
long double frexpl(long double, int *);
int ilogbl(long double);
long double ldexpl(long double, int);
long double modfl(long double, long double *);
long double scalbnl(long double, int);
long double scalblnl(long double, long);
long lrintl(long double);
long long llrintl(long double);
long lroundl(long double);
long long llroundl(long double);
long double remquol(long double, long double, int *);
long double nexttowardl(long double, long double);
long double fmal(long double, long double, long double);
long double nanl(const char *);
double j0(double);
double j1(double);
double jn(int, double);
double y0(double);
double y1(double);
double yn(int, double);
double scalb(double, double);
extern int signgam;
double lgamma_r(double, int *);
float lgammaf_r(float, int *);
long double lgammal_r(long double, int *);
float __exp10f(float);
double __exp10(double);
float __cospif(float);
double __cospi(double);
float __sinpif(float);
double __sinpi(double);
float __tanpif(float);
double __tanpi(double);
struct __float2 { float __sinval; float __cosval; };
struct __double2 { double __sinval; double __cosval; };
struct __float2 __sincosf_stret(float);
struct __double2 __sincos_stret(double);
struct __float2 __sincospif_stret(float);
struct __double2 __sincospi_stret(double);
__END_DECLS
#endif
