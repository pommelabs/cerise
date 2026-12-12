/* cerise: <mach/mach_init.h>, the ports and page size a task starts
   with. Written from the Mach kernel interface documentation. */
#ifndef _CERISE_MACH_MACH_INIT_H_
#define _CERISE_MACH_MACH_INIT_H_
#include <sys/cdefs.h>
#include <mach/mach_types.h>
__BEGIN_DECLS
extern mach_port_t mach_task_self_;
extern vm_size_t vm_page_size;
extern vm_size_t vm_page_mask;
extern int vm_page_shift;
mach_port_t mach_host_self(void);
mach_port_t mach_thread_self(void);
__END_DECLS
#define mach_task_self() mach_task_self_
#define current_task() mach_task_self()
#endif
