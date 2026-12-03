/* cerise: <mach/host_info.h>, what host_info() and host_statistics()
   report. Written from the host_info and host_basic_info pages of the
   Mach kernel interface documentation. */
#ifndef _CERISE_MACH_HOST_INFO_H_
#define _CERISE_MACH_HOST_INFO_H_
#include <stdint.h>
#include <mach/mach_types.h>
#include <mach/machine.h>

#define HOST_BASIC_INFO 1
#define HOST_VM_INFO 2
#define HOST_CPU_LOAD_INFO 3
#define HOST_VM_INFO64 4

struct host_basic_info {
    integer_t max_cpus;
    integer_t avail_cpus;
    natural_t memory_size;
    cpu_type_t cpu_type;
    cpu_subtype_t cpu_subtype;
    cpu_threadtype_t cpu_threadtype;
    integer_t physical_cpu;
    integer_t physical_cpu_max;
    integer_t logical_cpu;
    integer_t logical_cpu_max;
    uint64_t max_mem;
} __attribute__((packed, aligned(4)));
typedef struct host_basic_info host_basic_info_data_t;
typedef struct host_basic_info *host_basic_info_t;
#define HOST_BASIC_INFO_COUNT ((mach_msg_type_number_t)(sizeof(host_basic_info_data_t) / sizeof(integer_t)))
#endif
