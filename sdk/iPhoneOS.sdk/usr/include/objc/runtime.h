#ifndef _CERISE_OBJC_RUNTIME_H_
#define _CERISE_OBJC_RUNTIME_H_
#include <objc/objc.h>
OBJC_EXPORT Class _Nullable objc_getClass(const char * _Nonnull name);
OBJC_EXPORT Class _Nullable object_getClass(id _Nullable obj);
OBJC_EXPORT const char * _Nonnull class_getName(Class _Nullable cls);
#endif
