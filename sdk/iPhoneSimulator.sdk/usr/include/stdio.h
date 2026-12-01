/* cerise: minimal stdio. */
#ifndef _CERISE_STDIO_H_
#define _CERISE_STDIO_H_
#include <stddef.h>
#include <stdarg.h>

typedef struct __sFILE FILE;
extern FILE *__stdinp, *__stdoutp, *__stderrp;
#define stdin __stdinp
#define stdout __stdoutp
#define stderr __stderrp

int printf(const char *restrict, ...);
int fprintf(FILE *restrict, const char *restrict, ...);
int snprintf(char *restrict, size_t, const char *restrict, ...);
int vsnprintf(char *restrict, size_t, const char *restrict, va_list);
int puts(const char *);
int fflush(FILE *);
#endif
