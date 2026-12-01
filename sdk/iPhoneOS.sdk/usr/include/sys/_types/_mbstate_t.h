/* cerise: mbstate_t on its own (libc++ includes this on Darwin). */
#ifndef _CERISE_MBSTATE_T
#define _CERISE_MBSTATE_T
#include <sys/_types.h>
typedef __mbstate_t mbstate_t;
#endif
