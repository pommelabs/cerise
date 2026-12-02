/* cerise: Objective-C exceptions (@throw, @try/@catch). */
#ifndef _CERISE_OBJC_EXCEPTION_H_
#define _CERISE_OBJC_EXCEPTION_H_
#include <objc/objc.h>

OBJC_EXPORT void objc_exception_throw(id _Nonnull exception);
OBJC_EXPORT void objc_exception_rethrow(void);
OBJC_EXPORT id _Nonnull objc_begin_catch(void * _Nonnull exc_buf);
OBJC_EXPORT void objc_end_catch(void);
OBJC_EXPORT void objc_terminate(void);

typedef void (*objc_uncaught_exception_handler)(id _Null_unspecified exception);
OBJC_EXPORT objc_uncaught_exception_handler _Nonnull
objc_setUncaughtExceptionHandler(objc_uncaught_exception_handler _Nonnull fn);
#endif
