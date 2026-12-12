/* cerise: <mach/vm_types.h>, the integer and address types of the Mach
   interfaces. Written from the Mach kernel interface documentation. */
#ifndef _CERISE_MACH_VM_TYPES_H_
#define _CERISE_MACH_VM_TYPES_H_
#include <stdint.h>
#include <sys/_types/_mach_port_t.h>
typedef unsigned int natural_t;
typedef int integer_t;
typedef uintptr_t vm_offset_t;
typedef uintptr_t vm_size_t;
typedef vm_offset_t vm_address_t;
typedef uint64_t mach_vm_address_t;
typedef uint64_t mach_vm_size_t;
typedef int vm_prot_t;
typedef mach_port_t vm_map_t;
#endif
