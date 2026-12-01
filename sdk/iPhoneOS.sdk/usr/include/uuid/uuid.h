/* cerise: <uuid/uuid.h>, the DCE UUID routines. Sizes measured from the
   iOS SDK. */
#ifndef _UUID_UUID_H
#define _UUID_UUID_H
#include <sys/cdefs.h>

#ifndef _UUID_T
#define _UUID_T
typedef unsigned char uuid_t[16];
#endif
#ifndef _UUID_STRING_T
#define _UUID_STRING_T
typedef char uuid_string_t[37];
#endif

__BEGIN_DECLS
void uuid_clear(uuid_t uu);
int uuid_compare(const uuid_t uu1, const uuid_t uu2);
void uuid_copy(uuid_t dst, const uuid_t src);
void uuid_generate(uuid_t out);
void uuid_generate_random(uuid_t out);
void uuid_generate_time(uuid_t out);
int uuid_is_null(const uuid_t uu);
int uuid_parse(const uuid_string_t in, uuid_t uu);
void uuid_unparse(const uuid_t uu, uuid_string_t out);
void uuid_unparse_lower(const uuid_t uu, uuid_string_t out);
void uuid_unparse_upper(const uuid_t uu, uuid_string_t out);
__END_DECLS
#endif
