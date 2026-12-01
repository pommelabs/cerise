/* cerise: quality-of-service classes. */
#ifndef _CERISE_SYS_QOS_H_
#define _CERISE_SYS_QOS_H_
#include <sys/cdefs.h>
typedef unsigned int qos_class_t;
#define QOS_CLASS_USER_INTERACTIVE 33
#define QOS_CLASS_USER_INITIATED 25
#define QOS_CLASS_DEFAULT 21
#define QOS_CLASS_UTILITY 17
#define QOS_CLASS_BACKGROUND 9
#define QOS_CLASS_UNSPECIFIED 0
#define QOS_MIN_RELATIVE_PRIORITY (-15)
__BEGIN_DECLS
qos_class_t qos_class_self(void);
qos_class_t qos_class_main(void);
__END_DECLS
#endif
