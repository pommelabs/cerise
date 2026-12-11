/* cerise: Security's reference-counted protocol objects. Written from
   Apple's Security documentation (sec_protocol_options_t and friends). */
#ifndef _CERISE_SECURITY_SECPROTOCOLOBJECT_H_
#define _CERISE_SECURITY_SECPROTOCOLOBJECT_H_
#include <os/object.h>
#if OS_OBJECT_USE_OBJC
#define SEC_OBJECT_DECL(type) OS_OBJECT_DECL(type)
#define SEC_RETURNS_RETAINED OS_OBJECT_RETURNS_RETAINED
#else
#define SEC_OBJECT_DECL(type) typedef struct type##_s *type##_t
#define SEC_RETURNS_RETAINED
#endif
#endif
