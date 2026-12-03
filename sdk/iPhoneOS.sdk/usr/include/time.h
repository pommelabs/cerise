/* cerise: <time.h> (C17 7.27, POSIX). */
#ifndef _CERISE_TIME_H_
#define _CERISE_TIME_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#define __need_size_t
#define __need_NULL
#include <stddef.h>
#include <sys/_timespec.h>

#ifndef _CERISE_CLOCK_T
#define _CERISE_CLOCK_T
typedef __clock_t clock_t;
#endif
#ifndef _CERISE_TIME_T
#define _CERISE_TIME_T
typedef __time_t time_t;
#endif

struct tm {
	int tm_sec;
	int tm_min;
	int tm_hour;
	int tm_mday;
	int tm_mon;
	int tm_year;
	int tm_wday;
	int tm_yday;
	int tm_isdst;
	long tm_gmtoff;
	char *tm_zone;
};

#define CLOCKS_PER_SEC 0xf4240UL
/* An enum, as on iOS, so Swift imports clockid_t as a struct and the
   CLOCK_* names as its values. */
typedef enum {
	_CLOCK_REALTIME = 0,
#define CLOCK_REALTIME _CLOCK_REALTIME
	_CLOCK_MONOTONIC = 6,
#define CLOCK_MONOTONIC _CLOCK_MONOTONIC
	_CLOCK_MONOTONIC_RAW = 4,
#define CLOCK_MONOTONIC_RAW _CLOCK_MONOTONIC_RAW
	_CLOCK_MONOTONIC_RAW_APPROX = 5,
#define CLOCK_MONOTONIC_RAW_APPROX _CLOCK_MONOTONIC_RAW_APPROX
	_CLOCK_UPTIME_RAW = 8,
#define CLOCK_UPTIME_RAW _CLOCK_UPTIME_RAW
	_CLOCK_UPTIME_RAW_APPROX = 9,
#define CLOCK_UPTIME_RAW_APPROX _CLOCK_UPTIME_RAW_APPROX
	_CLOCK_PROCESS_CPUTIME_ID = 12,
#define CLOCK_PROCESS_CPUTIME_ID _CLOCK_PROCESS_CPUTIME_ID
	_CLOCK_THREAD_CPUTIME_ID = 16
#define CLOCK_THREAD_CPUTIME_ID _CLOCK_THREAD_CPUTIME_ID
} clockid_t;
#define TIME_UTC 1

__BEGIN_DECLS
extern char *tzname[];
extern int getdate_err;
extern long timezone;
extern int daylight;

char *asctime(const struct tm *);
clock_t clock(void);
char *ctime(const time_t *);
double difftime(time_t, time_t);
struct tm *getdate(const char *);
struct tm *gmtime(const time_t *);
struct tm *localtime(const time_t *);
time_t mktime(struct tm *);
size_t strftime(char *__restrict, size_t, const char *__restrict, const struct tm *__restrict) __strftimelike(3);
char *strptime(const char *__restrict, const char *__restrict, struct tm *__restrict);
time_t time(time_t *);
void tzset(void);
char *asctime_r(const struct tm *__restrict, char *__restrict);
char *ctime_r(const time_t *, char *);
struct tm *gmtime_r(const time_t *__restrict, struct tm *__restrict);
struct tm *localtime_r(const time_t *__restrict, struct tm *__restrict);
time_t posix2time(time_t);
void tzsetwall(void);
time_t time2posix(time_t);
time_t timelocal(struct tm *const);
time_t timegm(struct tm *const);
int nanosleep(const struct timespec *, struct timespec *);
int clock_getres(clockid_t, struct timespec *);
int clock_gettime(clockid_t, struct timespec *);
__uint64_t clock_gettime_nsec_np(clockid_t);
int clock_settime(clockid_t, const struct timespec *);
int timespec_get(struct timespec *, int);
__END_DECLS
#endif
