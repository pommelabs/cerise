/* cerise: the VM calls in Mach's vm_map interface that apps use. */
#ifndef _CERISE_MACH_VM_MAP_H_
#define _CERISE_MACH_VM_MAP_H_
#include <sys/cdefs.h>
#include <mach/mach_types.h>
#include <mach/kern_return.h>

__BEGIN_DECLS
/* Copies size bytes at address in target_task into data, reporting how many
   were copied in outsize; fails, rather than faulting, on unmapped memory.
   Dart's objective_c package uses it to check a block pointer is readable. */
kern_return_t vm_read_overwrite(vm_map_t target_task, vm_address_t address, vm_size_t size,
                                vm_address_t data, vm_size_t *outsize);
__END_DECLS
#endif
