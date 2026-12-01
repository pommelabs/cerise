/* cerise: per-thread quality of service. */
#ifndef _CERISE_PTHREAD_QOS_H_
#define _CERISE_PTHREAD_QOS_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#include <sys/qos.h>
struct __cerise_pthread_attr;
typedef struct pthread_override_s *pthread_override_t;
__BEGIN_DECLS
int pthread_attr_set_qos_class_np(struct __cerise_pthread_attr *, qos_class_t, int);
int pthread_attr_get_qos_class_np(struct __cerise_pthread_attr *, qos_class_t *, int *);
int pthread_set_qos_class_self_np(qos_class_t, int);
int pthread_get_qos_class_np(__pthread_t, qos_class_t *, int *);
pthread_override_t pthread_override_qos_class_start_np(__pthread_t, qos_class_t, int);
int pthread_override_qos_class_end_np(pthread_override_t);
__END_DECLS
#endif
