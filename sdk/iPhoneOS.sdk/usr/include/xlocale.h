/* cerise: per-locale ("_l") variants of the C library, as on BSD and iOS. */
#ifndef _CERISE_XLOCALE_H_
#define _CERISE_XLOCALE_H_
#include <sys/cdefs.h>
#include <sys/_types.h>

struct _xlocale;
typedef struct _xlocale *locale_t;
struct lconv;
struct tm;
struct __sFILE;

#define LC_ALL_MASK 63
#define LC_COLLATE_MASK 1
#define LC_CTYPE_MASK 2
#define LC_MONETARY_MASK 8
#define LC_NUMERIC_MASK 16
#define LC_TIME_MASK 32
#define LC_MESSAGES_MASK 4
#define LC_GLOBAL_LOCALE ((locale_t)-1)
#define LC_C_LOCALE ((locale_t)0)

__BEGIN_DECLS
locale_t duplocale(locale_t);
int freelocale(locale_t);
struct lconv *localeconv_l(locale_t);
locale_t newlocale(int, const char *, locale_t);
const char *querylocale(int, locale_t);
locale_t uselocale(locale_t);
int ___mb_cur_max_l(locale_t);
#define MB_CUR_MAX_L(x) (___mb_cur_max_l(x))

/* ctype */
int digittoint_l(int, locale_t);
int isalnum_l(int, locale_t);
int isalpha_l(int, locale_t);
int isblank_l(int, locale_t);
int iscntrl_l(int, locale_t);
int isdigit_l(int, locale_t);
int isgraph_l(int, locale_t);
int ishexnumber_l(int, locale_t);
int isideogram_l(int, locale_t);
int islower_l(int, locale_t);
int isnumber_l(int, locale_t);
int isphonogram_l(int, locale_t);
int isprint_l(int, locale_t);
int ispunct_l(int, locale_t);
int isrune_l(int, locale_t);
int isspace_l(int, locale_t);
int isspecial_l(int, locale_t);
int isupper_l(int, locale_t);
int isxdigit_l(int, locale_t);
int tolower_l(int, locale_t);
int toupper_l(int, locale_t);

/* wctype */
typedef __uint32_t __cerise_wctype_t;
typedef int __cerise_wctrans_t;
int iswalnum_l(__wint_t, locale_t);
int iswalpha_l(__wint_t, locale_t);
int iswblank_l(__wint_t, locale_t);
int iswcntrl_l(__wint_t, locale_t);
int iswdigit_l(__wint_t, locale_t);
int iswgraph_l(__wint_t, locale_t);
int iswlower_l(__wint_t, locale_t);
int iswprint_l(__wint_t, locale_t);
int iswpunct_l(__wint_t, locale_t);
int iswspace_l(__wint_t, locale_t);
int iswupper_l(__wint_t, locale_t);
int iswxdigit_l(__wint_t, locale_t);
int iswctype_l(__wint_t, __cerise_wctype_t, locale_t);
__wint_t towlower_l(__wint_t, locale_t);
__wint_t towupper_l(__wint_t, locale_t);
__wint_t towctrans_l(__wint_t, __cerise_wctrans_t, locale_t);
__cerise_wctype_t wctype_l(const char *, locale_t);
__cerise_wctrans_t wctrans_l(const char *, locale_t);

/* stdlib */
double atof_l(const char *, locale_t);
int atoi_l(const char *, locale_t);
long atol_l(const char *, locale_t);
long long atoll_l(const char *, locale_t);
int mblen_l(const char *, __size_t, locale_t);
__size_t mbstowcs_l(__wchar_t *__restrict, const char *__restrict, __size_t, locale_t);
int mbtowc_l(__wchar_t *__restrict, const char *__restrict, __size_t, locale_t);
double strtod_l(const char *__restrict, char **__restrict, locale_t);
float strtof_l(const char *__restrict, char **__restrict, locale_t);
long strtol_l(const char *__restrict, char **__restrict, int, locale_t);
long double strtold_l(const char *__restrict, char **__restrict, locale_t);
long long strtoll_l(const char *__restrict, char **__restrict, int, locale_t);
unsigned long strtoul_l(const char *__restrict, char **__restrict, int, locale_t);
unsigned long long strtoull_l(const char *__restrict, char **__restrict, int, locale_t);
__size_t wcstombs_l(char *__restrict, const __wchar_t *__restrict, __size_t, locale_t);
int wctomb_l(char *, __wchar_t, locale_t);

/* string */
int strcoll_l(const char *, const char *, locale_t);
__size_t strxfrm_l(char *, const char *, __size_t, locale_t);
int strcasecmp_l(const char *, const char *, locale_t);
char *strcasestr_l(const char *, const char *, locale_t);
int strncasecmp_l(const char *, const char *, __size_t, locale_t);

/* stdio */
int asprintf_l(char **, locale_t, const char *, ...) __printflike(3, 4);
int dprintf_l(int, locale_t __restrict, const char *__restrict, ...) __printflike(3, 4);
int fprintf_l(struct __sFILE *__restrict, locale_t, const char *__restrict, ...) __printflike(3, 4);
int fscanf_l(struct __sFILE *__restrict, locale_t, const char *__restrict, ...) __scanflike(3, 4);
int printf_l(locale_t, const char *__restrict, ...) __printflike(2, 3);
int scanf_l(locale_t, const char *__restrict, ...) __scanflike(2, 3);
int snprintf_l(char *__restrict, __size_t, locale_t, const char *__restrict, ...) __printflike(4, 5);
int sprintf_l(char *__restrict, locale_t, const char *__restrict, ...) __printflike(3, 4);
int sscanf_l(const char *__restrict, locale_t, const char *__restrict, ...) __scanflike(3, 4);
int vasprintf_l(char **, locale_t, const char *, __va_list) __printflike(3, 0);
int vfprintf_l(struct __sFILE *__restrict, locale_t, const char *__restrict, __va_list) __printflike(3, 0);
int vprintf_l(locale_t, const char *__restrict, __va_list) __printflike(2, 0);
int vsnprintf_l(char *__restrict, __size_t, locale_t, const char *__restrict, __va_list) __printflike(4, 0);
int vsprintf_l(char *__restrict, locale_t, const char *__restrict, __va_list) __printflike(3, 0);
int vsscanf_l(const char *__restrict, locale_t, const char *__restrict, __va_list) __scanflike(3, 0);

/* time */
__size_t strftime_l(char *__restrict, __size_t, const char *__restrict, const struct tm *__restrict, locale_t) __strftimelike(3);
char *strptime_l(const char *__restrict, const char *__restrict, struct tm *__restrict, locale_t);

/* wchar */
__wint_t btowc_l(int, locale_t);
__wint_t fgetwc_l(struct __sFILE *, locale_t);
__wint_t fputwc_l(__wchar_t, struct __sFILE *, locale_t);
__size_t mbrlen_l(const char *__restrict, __size_t, __mbstate_t *__restrict, locale_t);
__size_t mbrtowc_l(__wchar_t *__restrict, const char *__restrict, __size_t, __mbstate_t *__restrict, locale_t);
int mbsinit_l(const __mbstate_t *, locale_t);
__size_t mbsnrtowcs_l(__wchar_t *__restrict, const char **__restrict, __size_t, __size_t, __mbstate_t *__restrict, locale_t);
__size_t mbsrtowcs_l(__wchar_t *__restrict, const char **__restrict, __size_t, __mbstate_t *__restrict, locale_t);
__size_t wcrtomb_l(char *__restrict, __wchar_t, __mbstate_t *__restrict, locale_t);
int wcscoll_l(const __wchar_t *, const __wchar_t *, locale_t);
__size_t wcsftime_l(__wchar_t *__restrict, __size_t, const __wchar_t *__restrict, const struct tm *__restrict, locale_t);
__size_t wcsnrtombs_l(char *__restrict, const __wchar_t **__restrict, __size_t, __size_t, __mbstate_t *__restrict, locale_t);
__size_t wcsrtombs_l(char *__restrict, const __wchar_t **__restrict, __size_t, __mbstate_t *__restrict, locale_t);
double wcstod_l(const __wchar_t *__restrict, __wchar_t **__restrict, locale_t);
float wcstof_l(const __wchar_t *__restrict, __wchar_t **__restrict, locale_t);
long wcstol_l(const __wchar_t *__restrict, __wchar_t **__restrict, int, locale_t);
long double wcstold_l(const __wchar_t *__restrict, __wchar_t **__restrict, locale_t);
long long wcstoll_l(const __wchar_t *__restrict, __wchar_t **__restrict, int, locale_t);
unsigned long wcstoul_l(const __wchar_t *__restrict, __wchar_t **__restrict, int, locale_t);
unsigned long long wcstoull_l(const __wchar_t *__restrict, __wchar_t **__restrict, int, locale_t);
__size_t wcsxfrm_l(__wchar_t *__restrict, const __wchar_t *__restrict, __size_t, locale_t);
int wctob_l(__wint_t, locale_t);
int wcwidth_l(__wchar_t, locale_t);
int swprintf_l(__wchar_t *__restrict, __size_t, locale_t, const __wchar_t *__restrict, ...);
int swscanf_l(const __wchar_t *__restrict, locale_t, const __wchar_t *__restrict, ...);
int vswprintf_l(__wchar_t *__restrict, __size_t, locale_t, const __wchar_t *__restrict, __va_list);
__END_DECLS
#endif
