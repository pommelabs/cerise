/* cerise: <strings.h> (POSIX). */
#ifndef _CERISE_STRINGS_H_
#define _CERISE_STRINGS_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/_types.h>

__BEGIN_DECLS
int bcmp(const void *, const void *, size_t);
void bcopy(const void *, void *, size_t);
void bzero(void *, size_t);
char *index(const char *, int);
char *rindex(const char *, int);
int ffs(int);
int ffsl(long);
int ffsll(long long);
int fls(int);
int flsl(long);
int flsll(long long);
int strcasecmp(const char *, const char *);
int strncasecmp(const char *, const char *, size_t);
__END_DECLS
#endif
