/* cerise: section lookup. */
#ifndef _CERISE_MACH_O_GETSECT_H_
#define _CERISE_MACH_O_GETSECT_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <mach-o/loader.h>
__BEGIN_DECLS
uint8_t *getsectiondata(const struct mach_header_64 *, const char *, const char *, unsigned long *);
uint8_t *getsegmentdata(const struct mach_header_64 *, const char *, unsigned long *);
const struct section_64 *getsectbynamefromheader_64(const struct mach_header_64 *, const char *, const char *);
__END_DECLS
#endif
