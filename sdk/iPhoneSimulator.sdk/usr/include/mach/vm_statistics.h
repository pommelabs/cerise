/* cerise: <mach/vm_statistics.h>, a subset: the tags that mark an app's own
   virtual memory regions (passed as the file descriptor of an anonymous
   mmap, or in vm_allocate's flags), which memory tools show by tag. Values
   from osfmk/mach/vm_statistics.h in XNU, Apple's open-source kernel
   (APSL 2.0, github.com/apple-oss-distributions/xnu). */
#ifndef _CERISE_MACH_VM_STATISTICS_H_
#define _CERISE_MACH_VM_STATISTICS_H_

/* A tag in the top byte of the flags. */
#define VM_MAKE_TAG(tag) ((tag) << 24)
#define VM_GET_FLAGS_ALIAS(flags, alias) ((alias) = (((flags) >> 24) & 0xff))

/* Sixteen tags for applications to use as they like. */
#define VM_MEMORY_APPLICATION_SPECIFIC_1 240
#define VM_MEMORY_APPLICATION_SPECIFIC_2 241
#define VM_MEMORY_APPLICATION_SPECIFIC_3 242
#define VM_MEMORY_APPLICATION_SPECIFIC_4 243
#define VM_MEMORY_APPLICATION_SPECIFIC_5 244
#define VM_MEMORY_APPLICATION_SPECIFIC_6 245
#define VM_MEMORY_APPLICATION_SPECIFIC_7 246
#define VM_MEMORY_APPLICATION_SPECIFIC_8 247
#define VM_MEMORY_APPLICATION_SPECIFIC_9 248
#define VM_MEMORY_APPLICATION_SPECIFIC_10 249
#define VM_MEMORY_APPLICATION_SPECIFIC_11 250
#define VM_MEMORY_APPLICATION_SPECIFIC_12 251
#define VM_MEMORY_APPLICATION_SPECIFIC_13 252
#define VM_MEMORY_APPLICATION_SPECIFIC_14 253
#define VM_MEMORY_APPLICATION_SPECIFIC_15 254
#define VM_MEMORY_APPLICATION_SPECIFIC_16 255

#endif
