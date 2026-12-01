/* cerise: access to the C runtime's startup variables. */
#ifndef _CRT_EXTERNS_H_
#define _CRT_EXTERNS_H_
#include <sys/cdefs.h>
__BEGIN_DECLS
extern char ***_NSGetArgv(void);
extern int *_NSGetArgc(void);
extern char ***_NSGetEnviron(void);
extern char **_NSGetProgname(void);
struct mach_header_64;
extern struct mach_header_64 *_NSGetMachExecuteHeader(void);
__END_DECLS
#endif
