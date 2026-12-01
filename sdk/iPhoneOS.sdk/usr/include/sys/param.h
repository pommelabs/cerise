/* cerise: <sys/param.h> (BSD system parameters). */
#ifndef _CERISE_SYS_PARAM_H_
#define _CERISE_SYS_PARAM_H_
#include <sys/types.h>
#include <sys/syslimits.h>
#include <machine/endian.h>
#include <limits.h>
#include <signal.h>

#define MAXCOMLEN 16
#define MAXINTERP 64
#define MAXLOGNAME 255
#define MAXSYMLINKS 32
#define NOFILE 0x100
#define NGROUPS 16
#define NCARGS 0x40000
#define NBBY 8
#define MAXPATHLEN 0x400
#define MAXHOSTNAMELEN 0x100
#define MAXBSIZE 0x100000
#define DEV_BSIZE 0x200
#define MAXFRAG 8
#define MAXUPRC CHILD_MAX
#define NODEV ((dev_t)-1)
#define CBLOCK 64
#define setbit(a, i) (((unsigned char *)(a))[(i) / NBBY] |= 1 << ((i) % NBBY))
#define clrbit(a, i) (((unsigned char *)(a))[(i) / NBBY] &= ~(1 << ((i) % NBBY)))
#define isset(a, i) (((unsigned char *)(a))[(i) / NBBY] & (1 << ((i) % NBBY)))
#define isclr(a, i) ((((unsigned char *)(a))[(i) / NBBY] & (1 << ((i) % NBBY))) == 0)
#define roundup(x, y) ((((x) % (y)) == 0) ? (x) : ((x) + ((y) - ((x) % (y)))))
#define powerof2(x) ((((x) - 1) & (x)) == 0)
#define MIN(a, b) (((a) < (b)) ? (a) : (b))
#define MAX(a, b) (((a) > (b)) ? (a) : (b))
#endif
