/* cerise: <os/proc.h>. Written from Apple's documentation for
   os_proc_available_memory. */
#ifndef _CERISE_OS_PROC_H_
#define _CERISE_OS_PROC_H_
#include <sys/cdefs.h>
#include <stddef.h>
#include <os/availability.h>

__BEGIN_DECLS
API_AVAILABLE(ios(13.0))
size_t os_proc_available_memory(void);
__END_DECLS
#endif
