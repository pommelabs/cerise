/* cerise: block runtime entry points (clang's Blocks ABI). */
#ifndef _CERISE_BLOCK_H_
#define _CERISE_BLOCK_H_
#include <sys/cdefs.h>
__BEGIN_DECLS
extern void *_Block_copy(const void *);
extern void _Block_release(const void *);
extern void _Block_object_assign(void *, const void *, const int);
extern void _Block_object_dispose(const void *, const int);
extern void *_NSConcreteGlobalBlock[32];
extern void *_NSConcreteStackBlock[32];
__END_DECLS
#define Block_copy(...) ((__typeof(__VA_ARGS__))_Block_copy((const void *)(__VA_ARGS__)))
#define Block_release(...) _Block_release((const void *)(__VA_ARGS__))
#endif
