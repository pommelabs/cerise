/* cerise: minimal stdlib. */
#ifndef _CERISE_STDLIB_H_
#define _CERISE_STDLIB_H_
#include <stddef.h>
void *malloc(size_t);
void *calloc(size_t, size_t);
void *realloc(void *, size_t);
void free(void *);
void abort(void) __attribute__((noreturn));
void exit(int) __attribute__((noreturn));
int atoi(const char *);
#define EXIT_SUCCESS 0
#define EXIT_FAILURE 1
#endif
