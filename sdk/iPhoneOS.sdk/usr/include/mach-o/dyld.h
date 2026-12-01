/* cerise: dyld image queries. */
#ifndef _CERISE_MACH_O_DYLD_H_
#define _CERISE_MACH_O_DYLD_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <stdbool.h>
#include <mach-o/loader.h>
__BEGIN_DECLS
uint32_t _dyld_image_count(void);
const struct mach_header *_dyld_get_image_header(uint32_t);
intptr_t _dyld_get_image_vmaddr_slide(uint32_t);
const char *_dyld_get_image_name(uint32_t);
void _dyld_register_func_for_add_image(void (*)(const struct mach_header *, intptr_t));
void _dyld_register_func_for_remove_image(void (*)(const struct mach_header *, intptr_t));
int32_t NSVersionOfRunTimeLibrary(const char *);
int32_t NSVersionOfLinkTimeLibrary(const char *);
int _NSGetExecutablePath(char *, uint32_t *);
const struct mach_header *_dyld_get_prog_image_header(void);
bool _dyld_shared_cache_contains_path(const char *);
const char *dyld_image_path_containing_address(const void *);
__END_DECLS
#endif
