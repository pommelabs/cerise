#ifndef _CERISE_SYS__TIMESPEC_H_
#define _CERISE_SYS__TIMESPEC_H_
#include <sys/_types.h>
struct timespec {
	__time_t tv_sec;
	long tv_nsec;
};
struct timeval {
	__time_t tv_sec;
	__suseconds_t tv_usec;
};
#endif
