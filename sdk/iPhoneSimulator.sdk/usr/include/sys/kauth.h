/* cerise: <sys/kauth.h>, the identity types the user-space ACL interface
   shares with the kernel (layout as in Apple's open-source XNU, APSL 2.0). */
#ifndef _CERISE_SYS_KAUTH_H_
#define _CERISE_SYS_KAUTH_H_
#include <sys/cdefs.h>
#include <sys/types.h>
#include <ntsid.h>

#define KAUTH_GUID_SIZE 16
typedef struct {
	unsigned char g_guid[KAUTH_GUID_SIZE];
} guid_t;
#endif
