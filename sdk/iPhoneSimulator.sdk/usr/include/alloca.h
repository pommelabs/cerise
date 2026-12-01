#ifndef _CERISE_ALLOCA_H_
#define _CERISE_ALLOCA_H_
#include <sys/_types.h>
#define alloca(n) __builtin_alloca(n)
#endif
