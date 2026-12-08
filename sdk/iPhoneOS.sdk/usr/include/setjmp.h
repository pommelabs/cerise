/* cerise: <setjmp.h> (C17 7.13, POSIX). Buffer sizes are iOS's. */
#ifndef _CERISE_SETJMP_H_
#define _CERISE_SETJMP_H_
#include <sys/cdefs.h>

#if defined(__arm64__) || defined(__aarch64__)
#define _JBLEN ((192) / 4)
#elif defined(__arm__)
/* r4-r8, r10, fp, sp, lr, the d8-d15 callee-saved VFP registers, the
   signal mask and a flag word. */
#define _JBLEN (10 + 16 + 2)
#else
#define _JBLEN 37
#endif
typedef int jmp_buf[_JBLEN];
typedef int sigjmp_buf[_JBLEN + 1];

__BEGIN_DECLS
int setjmp(jmp_buf) __attribute__((__returns_twice__));
void longjmp(jmp_buf, int) __dead2;
int _setjmp(jmp_buf) __attribute__((__returns_twice__));
void _longjmp(jmp_buf, int) __dead2;
int sigsetjmp(sigjmp_buf, int) __attribute__((__returns_twice__));
void siglongjmp(sigjmp_buf, int) __dead2;
void longjmperror(void);
__END_DECLS
#endif
