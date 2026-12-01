/* cerise: mach_port_t, for headers that need it without all of <mach/port.h>. */
#ifndef _MACH_PORT_T
#define _MACH_PORT_T
#include <sys/_types.h>
typedef __mach_port_t mach_port_t;
#endif
