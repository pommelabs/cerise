/* cerise: @synchronized support. */
#ifndef _CERISE_OBJC_SYNC_H_
#define _CERISE_OBJC_SYNC_H_
#include <objc/objc.h>
OBJC_EXPORT int objc_sync_enter(id _Nonnull obj) OBJC_AVAILABLE(10.3, 2.0, 9.0, 1.0, 2.0);
OBJC_EXPORT int objc_sync_exit(id _Nonnull obj) OBJC_AVAILABLE(10.3, 2.0, 9.0, 1.0, 2.0);
#endif
