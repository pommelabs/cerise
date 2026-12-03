/* cerise: quality-of-service classes. As on iOS, qos_class_t is an enum
   with unsigned int as its underlying type where the compiler supports
   that (Objective-C, C++, and Swift's importer), so Swift imports it as a
   struct with QOS_CLASS_* constants. */
#ifndef _CERISE_SYS_QOS_H_
#define _CERISE_SYS_QOS_H_
#include <sys/cdefs.h>

#define __QOS_ENUM(name, type, ...) enum { __VA_ARGS__ }; typedef type name##_t
#if defined(__cplusplus) || defined(__OBJC__) || __LP64__
#if defined(__has_feature) && defined(__has_extension)
#if __has_feature(objc_fixed_enum) || __has_extension(cxx_strong_enums)
#undef __QOS_ENUM
#define __QOS_ENUM(name, type, ...) typedef enum : type { __VA_ARGS__ } name##_t
#endif
#endif
#endif

__QOS_ENUM(qos_class, unsigned int,
	QOS_CLASS_USER_INTERACTIVE = 0x21,
	QOS_CLASS_USER_INITIATED = 0x19,
	QOS_CLASS_DEFAULT = 0x15,
	QOS_CLASS_UTILITY = 0x11,
	QOS_CLASS_BACKGROUND = 0x09,
	QOS_CLASS_UNSPECIFIED = 0x00,
);
#undef __QOS_ENUM

#define QOS_MIN_RELATIVE_PRIORITY (-15)
__BEGIN_DECLS
qos_class_t qos_class_self(void);
qos_class_t qos_class_main(void);
__END_DECLS
#endif
