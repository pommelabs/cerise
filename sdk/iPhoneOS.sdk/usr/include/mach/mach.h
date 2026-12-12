/* cerise: the Mach calls apps use. */
#ifndef _CERISE_MACH_MACH_H_
#define _CERISE_MACH_MACH_H_
#include <sys/cdefs.h>
#include <mach/mach_types.h>
#include <mach/mach_init.h>
#include <mach/exception_types.h>
#include <mach/message.h>
#include <mach/kern_return.h>
#include <mach/mach_time.h>
#include <mach/clock_types.h>
#include <mach/mach_host.h>
#include <mach/vm_map.h>

#define VM_PROT_NONE 0
#define VM_PROT_READ 1
#define VM_PROT_WRITE 2
#define VM_PROT_EXECUTE 4
#define VM_FLAGS_FIXED 0
#define VM_FLAGS_ANYWHERE 1
#define TASK_VM_INFO 22
#define TASK_THREAD_TIMES_INFO 3
#define MACH_TASK_BASIC_INFO 20
#define THREAD_BASIC_INFO 3
#define THREAD_EXTENDED_INFO 5
#define THREAD_IDENTIFIER_INFO 4
#define TH_USAGE_SCALE 1000
#define TH_FLAGS_IDLE 2
#define TH_STATE_RUNNING 1
#define CPU_STATE_USER 0
#define CPU_STATE_SYSTEM 1
#define CPU_STATE_IDLE 2
#define CPU_STATE_NICE 3
#define CPU_STATE_MAX 4
#define MACH_MSG_TYPE_MAKE_SEND 20
#define MACH_PORT_RIGHT_RECEIVE 1U
#define SYNC_POLICY_FIFO 0
#define THREAD_TIME_CONSTRAINT_POLICY 2
#define THREAD_PRECEDENCE_POLICY 3

__BEGIN_DECLS
kern_return_t task_info(task_name_t, task_flavor_t, task_info_t, mach_msg_type_number_t *);
kern_return_t task_threads(task_t, thread_act_array_t *, mach_msg_type_number_t *);
kern_return_t thread_info(thread_act_t, thread_flavor_t, thread_info_t, mach_msg_type_number_t *);
kern_return_t host_statistics(host_t, host_flavor_t, host_info_t, mach_msg_type_number_t *);
kern_return_t host_statistics64(host_t, host_flavor_t, host_info64_t, mach_msg_type_number_t *);
kern_return_t host_page_size(host_t, vm_size_t *);
#define SYSTEM_CLOCK 0
#define CALENDAR_CLOCK 1
#define REALTIME_CLOCK 0
kern_return_t host_get_clock_service(host_t, clock_id_t, clock_serv_t *);
kern_return_t clock_get_time(clock_serv_t, mach_timespec_t *);
kern_return_t vm_deallocate(vm_map_t, vm_address_t, vm_size_t);
kern_return_t vm_allocate(vm_map_t, vm_address_t *, vm_size_t, int);
kern_return_t mach_vm_allocate(vm_map_t, mach_vm_address_t *, mach_vm_size_t, int);
kern_return_t mach_vm_deallocate(vm_map_t, mach_vm_address_t, mach_vm_size_t);
kern_return_t mach_port_deallocate(ipc_space_t, mach_port_name_t);
kern_return_t mach_port_allocate(ipc_space_t, natural_t, mach_port_name_t *);
kern_return_t mach_port_insert_right(ipc_space_t, mach_port_name_t, mach_port_t, mach_msg_type_name_t);
kern_return_t task_set_exception_ports(task_t, exception_mask_t, mach_port_t, exception_behavior_t, thread_state_flavor_t);
mach_msg_return_t mach_msg_server(boolean_t (*)(mach_msg_header_t *, mach_msg_header_t *), mach_msg_size_t, mach_port_t, mach_msg_options_t);
kern_return_t thread_policy_set(thread_act_t, natural_t, integer_t *, mach_msg_type_number_t);
kern_return_t thread_policy_get(thread_act_t, natural_t, integer_t *, mach_msg_type_number_t *, boolean_t *);
kern_return_t thread_suspend(thread_act_t);
kern_return_t thread_resume(thread_act_t);
char *mach_error_string(kern_return_t);
__END_DECLS
#endif
