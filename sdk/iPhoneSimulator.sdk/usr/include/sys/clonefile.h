/* cerise: <sys/clonefile.h>, copy-on-write file clones (clonefile(2), iOS
   10). Flag values follow Apple's open-source XNU (APSL 2.0). */
#ifndef _CERISE_SYS_CLONEFILE_H_
#define _CERISE_SYS_CLONEFILE_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <Availability.h>

#define CLONE_NOFOLLOW 0x0001
#define CLONE_NOOWNERCOPY 0x0002
#define CLONE_ACL 0x0004
#define CLONE_NOFOLLOW_ANY 0x0008
#define CLONE_RESOLVE_BENEATH 0x0010

__BEGIN_DECLS
int clonefileat(int, const char *, int, const char *, uint32_t) __API_AVAILABLE(ios(10.0));
int fclonefileat(int, int, const char *, uint32_t) __API_AVAILABLE(ios(10.0));
int clonefile(const char *, const char *, uint32_t) __API_AVAILABLE(ios(10.0));
__END_DECLS
#endif
