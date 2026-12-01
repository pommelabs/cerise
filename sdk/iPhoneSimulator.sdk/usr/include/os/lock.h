/* cerise: os_unfair_lock. */
#ifndef _CERISE_OS_LOCK_H_
#define _CERISE_OS_LOCK_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <stdbool.h>
typedef struct os_unfair_lock_s {
	uint32_t _os_unfair_lock_opaque;
} os_unfair_lock, *os_unfair_lock_t;
#define OS_UNFAIR_LOCK_INIT ((os_unfair_lock){0})
typedef uint32_t os_unfair_lock_options_t;
#define OS_UNFAIR_LOCK_NONE ((os_unfair_lock_options_t)0x00000000)
__BEGIN_DECLS
void os_unfair_lock_lock(os_unfair_lock_t);
bool os_unfair_lock_trylock(os_unfair_lock_t);
void os_unfair_lock_unlock(os_unfair_lock_t);
void os_unfair_lock_assert_owner(const os_unfair_lock *);
void os_unfair_lock_assert_not_owner(const os_unfair_lock *);
void os_unfair_lock_lock_with_options(os_unfair_lock_t, os_unfair_lock_options_t);
__END_DECLS
#endif
