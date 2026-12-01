/* cerise: Mach clock types. */
#ifndef _CERISE_MACH_CLOCK_TYPES_H_
#define _CERISE_MACH_CLOCK_TYPES_H_
#include <mach/mach_types.h>
typedef int clock_res_t;
typedef int clock_id_t;
typedef int clock_flavor_t;
typedef struct mach_timespec {
	unsigned int tv_sec;
	int tv_nsec;
} mach_timespec_t;
#define NSEC_PER_USEC 1000ull
#define USEC_PER_SEC 1000000ull
#define NSEC_PER_SEC 1000000000ull
#define NSEC_PER_MSEC 1000000ull
#endif
