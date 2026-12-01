/* cerise: Objective-C message sending (see Apple's Objective-C Runtime
   reference). */
#ifndef _CERISE_OBJC_MESSAGE_H_
#define _CERISE_OBJC_MESSAGE_H_
#include <objc/objc.h>
#include <objc/runtime.h>

struct objc_super {
	__unsafe_unretained id _Nonnull receiver;
	__unsafe_unretained Class _Nonnull super_class;
};

/* Callers cast these to the right function type before calling. */
OBJC_EXPORT void objc_msgSend(void);
OBJC_EXPORT void objc_msgSendSuper(void);
OBJC_EXPORT void objc_msgSendSuper2(void);
OBJC_EXPORT void method_invoke(void);
OBJC_EXPORT void _objc_msgForward(void);
#if defined(__x86_64__)
OBJC_EXPORT void objc_msgSend_stret(void);
OBJC_EXPORT void objc_msgSendSuper_stret(void);
OBJC_EXPORT void objc_msgSend_fpret(void);
OBJC_EXPORT void objc_msgSend_fp2ret(void);
OBJC_EXPORT void method_invoke_stret(void);
OBJC_EXPORT void _objc_msgForward_stret(void);
#endif
#endif
