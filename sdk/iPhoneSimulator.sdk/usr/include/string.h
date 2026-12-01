/* cerise: <string.h> (C17 7.24, POSIX). */
#ifndef _CERISE_STRING_H_
#define _CERISE_STRING_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#define __need_size_t
#define __need_NULL
#include <stddef.h>

__BEGIN_DECLS
void *memchr(const void *, int, __size_t);
int memcmp(const void *, const void *, __size_t);
void *memcpy(void *__restrict, const void *__restrict, __size_t);
void *memmove(void *, const void *, __size_t);
void *memset(void *, int, __size_t);
char *strcat(char *__restrict, const char *__restrict);
char *strchr(const char *, int);
int strcmp(const char *, const char *);
int strcoll(const char *, const char *);
char *strcpy(char *__restrict, const char *__restrict);
__size_t strcspn(const char *, const char *);
char *strerror(int) __cold;
__size_t strlen(const char *);
char *strncat(char *__restrict, const char *__restrict, __size_t);
int strncmp(const char *, const char *, __size_t);
char *strncpy(char *__restrict, const char *__restrict, __size_t);
char *strpbrk(const char *, const char *);
char *strrchr(const char *, int);
__size_t strspn(const char *, const char *);
char *strstr(const char *, const char *);
char *strtok(char *__restrict, const char *__restrict);
__size_t strxfrm(char *__restrict, const char *__restrict, __size_t);

/* POSIX */
char *strtok_r(char *, const char *, char **);
int strerror_r(int, char *, __size_t);
char *strdup(const char *);
void *memccpy(void *__restrict, const void *__restrict, int, __size_t);
char *stpcpy(char *__restrict, const char *__restrict);
char *stpncpy(char *__restrict, const char *__restrict, __size_t);
char *strndup(const char *, __size_t);
__size_t strnlen(const char *, __size_t);
char *strsignal(int);
int memset_s(void *, __size_t, int, __size_t);

/* BSD */
void *memmem(const void *, __size_t, const void *, __size_t);
void memset_pattern4(void *, const void *, __size_t);
void memset_pattern8(void *, const void *, __size_t);
void memset_pattern16(void *, const void *, __size_t);
char *strcasestr(const char *, const char *);
char *strnstr(const char *, const char *, __size_t);
__size_t strlcat(char *, const char *, __size_t);
__size_t strlcpy(char *, const char *, __size_t);
void strmode(int, char *);
char *strsep(char **, const char *);
void swab(const void *__restrict, void *__restrict, __ssize_t);
int timingsafe_bcmp(const void *, const void *, __size_t);
int strsignal_r(int, char *, __size_t);
__END_DECLS

#include <strings.h>
#endif
