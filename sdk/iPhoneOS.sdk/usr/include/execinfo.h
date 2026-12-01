#ifndef _CERISE_EXECINFO_H_
#define _CERISE_EXECINFO_H_
#include <sys/cdefs.h>
__BEGIN_DECLS
int backtrace(void **, int);
char **backtrace_symbols(void *const *, int);
void backtrace_symbols_fd(void *const *, int, int);
__END_DECLS
#endif
