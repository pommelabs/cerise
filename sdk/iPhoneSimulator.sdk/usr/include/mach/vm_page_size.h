/* cerise: page sizes for the task and the kernel, and the macros that
 * round to them. Names and definitions from Apple's open-source XNU
 * (osfmk/mach/vm_page_size.h, APSL 2.0). */
#ifndef _MACH_VM_PAGE_SIZE_H_
#define _MACH_VM_PAGE_SIZE_H_
#include <mach/mach.h>
__BEGIN_DECLS
extern vm_size_t vm_kernel_page_size __OSX_AVAILABLE_STARTING(__MAC_10_9, __IPHONE_7_0);
extern vm_size_t vm_kernel_page_mask __OSX_AVAILABLE_STARTING(__MAC_10_9, __IPHONE_7_0);
extern int vm_kernel_page_shift __OSX_AVAILABLE_STARTING(__MAC_10_9, __IPHONE_7_0);
__END_DECLS
#define trunc_page_kernel(x) ((x) & (~vm_kernel_page_mask))
#define round_page_kernel(x) (vm_kernel_page_size + ((x - 1) & (~vm_kernel_page_mask)))
#endif
