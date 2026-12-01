/* cerise: CPU types. */
#ifndef _CERISE_MACH_MACHINE_H_
#define _CERISE_MACH_MACHINE_H_
#include <mach/mach_types.h>
typedef integer_t cpu_type_t;
typedef integer_t cpu_subtype_t;
typedef integer_t cpu_threadtype_t;
#define CPU_TYPE_ARM64 0x100000c
#define CPU_TYPE_X86_64 0x1000007
#define CPU_TYPE_ARM 12
#define CPU_ARCH_ABI64 0x1000000
#define CPU_SUBTYPE_ARM64_ALL 0
#define CPU_SUBTYPE_ARM64E 2
#define CPU_SUBTYPE_X86_64_ALL 3
#endif
