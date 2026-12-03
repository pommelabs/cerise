/* cerise: <mach/mach_host.h>, calls on the host port. Written from the
   host_info and host_statistics pages of the Mach kernel interface
   documentation. */
#ifndef _CERISE_MACH_MACH_HOST_H_
#define _CERISE_MACH_MACH_HOST_H_
#include <sys/cdefs.h>
#include <mach/mach_types.h>
#include <mach/kern_return.h>
#include <mach/host_info.h>
__BEGIN_DECLS
mach_port_t mach_host_self(void);
kern_return_t host_info(host_t host, host_flavor_t flavor, host_info_t host_info_out, mach_msg_type_number_t *host_info_outCnt);
kern_return_t host_statistics(host_t, host_flavor_t, host_info_t, mach_msg_type_number_t *);
kern_return_t host_statistics64(host_t, host_flavor_t, host_info64_t, mach_msg_type_number_t *);
kern_return_t host_page_size(host_t, vm_size_t *);
__END_DECLS
#endif
