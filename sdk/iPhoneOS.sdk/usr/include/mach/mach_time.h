/* cerise: Mach absolute time. */
#ifndef _CERISE_MACH_MACH_TIME_H_
#define _CERISE_MACH_MACH_TIME_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <mach/kern_return.h>
struct mach_timebase_info {
	uint32_t numer;
	uint32_t denom;
};
typedef struct mach_timebase_info *mach_timebase_info_t;
typedef struct mach_timebase_info mach_timebase_info_data_t;
__BEGIN_DECLS
kern_return_t mach_timebase_info(mach_timebase_info_t);
kern_return_t mach_wait_until(uint64_t);
uint64_t mach_absolute_time(void);
uint64_t mach_approximate_time(void);
uint64_t mach_continuous_time(void);
uint64_t mach_continuous_approximate_time(void);
__END_DECLS
#endif
