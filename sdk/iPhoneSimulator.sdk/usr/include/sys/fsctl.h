/* cerise: <sys/fsctl.h>. File system control calls, as the fsctl(2) manual
   page describes them. */
#ifndef _SYS_FSCTL_H_
#define _SYS_FSCTL_H_
#include <sys/cdefs.h>
#include <sys/ioctl.h>

__BEGIN_DECLS
int fsctl(const char *path, unsigned long request, void *data, unsigned int options);
int ffsctl(int fd, unsigned long request, void *data, unsigned int options);
__END_DECLS

#endif
