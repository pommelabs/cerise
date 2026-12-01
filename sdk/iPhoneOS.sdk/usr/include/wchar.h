/* cerise: <wchar.h> (C17 7.29). */
#ifndef _CERISE_WCHAR_H_
#define _CERISE_WCHAR_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#define __need_size_t
#define __need_wchar_t
#define __need_NULL
#include <stddef.h>
#include <stdarg.h>
#include <sys/_types/_mbstate_t.h>
#ifndef _CERISE_FILE_T
#define _CERISE_FILE_T
typedef struct __sFILE FILE;
#endif
struct tm;

#ifndef _CERISE_WINT_T
#define _CERISE_WINT_T
typedef __wint_t wint_t;
#endif
#define WEOF ((wint_t)-1)
#ifndef WCHAR_MAX
#define WCHAR_MAX __WCHAR_MAX__
#define WCHAR_MIN (-WCHAR_MAX - 1)
#endif

__BEGIN_DECLS
wint_t btowc(int);
wint_t fgetwc(FILE *);
wchar_t *fgetws(wchar_t *__restrict, int, FILE *__restrict);
wint_t fputwc(wchar_t, FILE *);
int fputws(const wchar_t *__restrict, FILE *__restrict);
int fwide(FILE *, int);
int fwprintf(FILE *__restrict, const wchar_t *__restrict, ...);
int fwscanf(FILE *__restrict, const wchar_t *__restrict, ...);
wint_t getwc(FILE *);
wint_t getwchar(void);
__size_t mbrlen(const char *__restrict, __size_t, mbstate_t *__restrict);
__size_t mbrtowc(wchar_t *__restrict, const char *__restrict, __size_t, mbstate_t *__restrict);
int mbsinit(const mbstate_t *);
__size_t mbsrtowcs(wchar_t *__restrict, const char **__restrict, __size_t, mbstate_t *__restrict);
wint_t putwc(wchar_t, FILE *);
wint_t putwchar(wchar_t);
int swprintf(wchar_t *__restrict, __size_t, const wchar_t *__restrict, ...);
int swscanf(const wchar_t *__restrict, const wchar_t *__restrict, ...);
wint_t ungetwc(wint_t, FILE *);
int vfwprintf(FILE *__restrict, const wchar_t *__restrict, va_list);
int vfwscanf(FILE *__restrict, const wchar_t *__restrict, va_list);
int vswprintf(wchar_t *__restrict, __size_t, const wchar_t *__restrict, va_list);
int vswscanf(const wchar_t *__restrict, const wchar_t *__restrict, va_list);
int vwprintf(const wchar_t *__restrict, va_list);
int vwscanf(const wchar_t *__restrict, va_list);
__size_t wcrtomb(char *__restrict, wchar_t, mbstate_t *__restrict);
wchar_t *wcscat(wchar_t *__restrict, const wchar_t *__restrict);
wchar_t *wcschr(const wchar_t *, wchar_t);
int wcscmp(const wchar_t *, const wchar_t *);
int wcscoll(const wchar_t *, const wchar_t *);
wchar_t *wcscpy(wchar_t *__restrict, const wchar_t *__restrict);
__size_t wcscspn(const wchar_t *, const wchar_t *);
__size_t wcsftime(wchar_t *__restrict, __size_t, const wchar_t *__restrict, const struct tm *__restrict);
__size_t wcslen(const wchar_t *);
wchar_t *wcsncat(wchar_t *__restrict, const wchar_t *__restrict, __size_t);
int wcsncmp(const wchar_t *, const wchar_t *, __size_t);
wchar_t *wcsncpy(wchar_t *__restrict, const wchar_t *__restrict, __size_t);
wchar_t *wcspbrk(const wchar_t *, const wchar_t *);
wchar_t *wcsrchr(const wchar_t *, wchar_t);
__size_t wcsrtombs(char *__restrict, const wchar_t **__restrict, __size_t, mbstate_t *__restrict);
__size_t wcsspn(const wchar_t *, const wchar_t *);
wchar_t *wcsstr(const wchar_t *__restrict, const wchar_t *__restrict);
__size_t wcsxfrm(wchar_t *__restrict, const wchar_t *__restrict, __size_t);
int wctob(wint_t);
double wcstod(const wchar_t *__restrict, wchar_t **__restrict);
float wcstof(const wchar_t *__restrict, wchar_t **__restrict);
long double wcstold(const wchar_t *__restrict, wchar_t **__restrict);
wchar_t *wcstok(wchar_t *__restrict, const wchar_t *__restrict, wchar_t **__restrict);
long wcstol(const wchar_t *__restrict, wchar_t **__restrict, int);
long long wcstoll(const wchar_t *__restrict, wchar_t **__restrict, int);
unsigned long wcstoul(const wchar_t *__restrict, wchar_t **__restrict, int);
unsigned long long wcstoull(const wchar_t *__restrict, wchar_t **__restrict, int);
wchar_t *wmemchr(const wchar_t *, wchar_t, __size_t);
int wmemcmp(const wchar_t *, const wchar_t *, __size_t);
wchar_t *wmemcpy(wchar_t *__restrict, const wchar_t *__restrict, __size_t);
wchar_t *wmemmove(wchar_t *, const wchar_t *, __size_t);
wchar_t *wmemset(wchar_t *, wchar_t, __size_t);
int wprintf(const wchar_t *__restrict, ...);
int wscanf(const wchar_t *__restrict, ...);
int wcswidth(const wchar_t *, __size_t);
int wcwidth(wchar_t);
__size_t mbsnrtowcs(wchar_t *__restrict, const char **__restrict, __size_t, __size_t, mbstate_t *__restrict);
wchar_t *wcpcpy(wchar_t *__restrict, const wchar_t *__restrict);
wchar_t *wcpncpy(wchar_t *__restrict, const wchar_t *__restrict, __size_t);
wchar_t *wcsdup(const wchar_t *);
int wcscasecmp(const wchar_t *, const wchar_t *);
int wcsncasecmp(const wchar_t *, const wchar_t *, __size_t);
__size_t wcsnlen(const wchar_t *, __size_t);
__size_t wcsnrtombs(char *__restrict, const wchar_t **__restrict, __size_t, __size_t, mbstate_t *__restrict);
FILE *open_wmemstream(wchar_t **, __size_t *);
__size_t wcslcat(wchar_t *, const wchar_t *, __size_t);
__size_t wcslcpy(wchar_t *, const wchar_t *, __size_t);
wchar_t *fgetwln(FILE *__restrict, __size_t *);
__END_DECLS
#endif
