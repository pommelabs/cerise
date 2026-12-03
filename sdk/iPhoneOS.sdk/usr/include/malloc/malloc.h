/* cerise: <malloc/malloc.h>: malloc zones and size queries. Only the calls
   are declared; the zone structure is opaque here. */
#ifndef _CERISE_MALLOC_MALLOC_H_
#define _CERISE_MALLOC_MALLOC_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/_types.h>
#include <stdbool.h>
typedef struct _malloc_zone_t malloc_zone_t;
typedef struct mstats {
	size_t bytes_total;
	size_t chunks_used;
	size_t bytes_used;
	size_t chunks_free;
	size_t bytes_free;
};
__BEGIN_DECLS
malloc_zone_t *malloc_default_zone(void);
malloc_zone_t *malloc_create_zone(size_t, unsigned);
void malloc_destroy_zone(malloc_zone_t *);
void *malloc_zone_malloc(malloc_zone_t *, size_t);
void *malloc_zone_calloc(malloc_zone_t *, size_t, size_t);
void *malloc_zone_valloc(malloc_zone_t *, size_t);
void malloc_zone_free(malloc_zone_t *, void *);
void *malloc_zone_realloc(malloc_zone_t *, void *, size_t);
void *malloc_zone_memalign(malloc_zone_t *, size_t, size_t);
malloc_zone_t *malloc_zone_from_ptr(const void *);
void malloc_set_zone_name(malloc_zone_t *, const char *);
const char *malloc_get_zone_name(malloc_zone_t *);
size_t malloc_size(const void *);
size_t malloc_good_size(size_t);
size_t malloc_zone_pressure_relief(malloc_zone_t *, size_t);
struct mstats mstats(void);
__END_DECLS
#endif
