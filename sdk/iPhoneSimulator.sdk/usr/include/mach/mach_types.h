/* cerise: basic Mach types. */
#ifndef _CERISE_MACH_MACH_TYPES_H_
#define _CERISE_MACH_MACH_TYPES_H_
#include <stdint.h>
#include <mach/kern_return.h>
#include <mach/boolean.h>
typedef unsigned int natural_t;
typedef int integer_t;
typedef natural_t mach_port_name_t;
#include <sys/_types/_mach_port_t.h>
typedef mach_port_t task_t;
typedef mach_port_t task_name_t;
typedef mach_port_t thread_t;
typedef mach_port_t thread_act_t;
typedef mach_port_t host_t;
typedef mach_port_t host_name_port_t;
typedef mach_port_t ipc_space_t;
typedef mach_port_t vm_map_t;
typedef mach_port_t clock_serv_t;
typedef thread_act_t *thread_act_array_t;
typedef integer_t *task_info_t;
typedef integer_t *thread_info_t;
typedef integer_t *host_info_t;
typedef integer_t *host_info64_t;
typedef natural_t task_flavor_t;
typedef natural_t thread_flavor_t;
typedef natural_t mach_msg_type_number_t;
typedef integer_t host_flavor_t;
#if defined(__arm64__) || defined(__aarch64__) || defined(__arm__)
typedef int boolean_t;
#else
typedef unsigned int boolean_t;
#endif
typedef uintptr_t vm_offset_t;
typedef uintptr_t vm_size_t;
typedef vm_offset_t vm_address_t;
typedef uint64_t mach_vm_address_t;
typedef uint64_t mach_vm_size_t;
typedef int vm_prot_t;
#define MACH_PORT_NULL 0
#define MACH_PORT_DEAD ((mach_port_t)~0)
#endif
