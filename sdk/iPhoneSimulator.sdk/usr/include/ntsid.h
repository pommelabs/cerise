/* cerise: <ntsid.h>, the Windows security identifier Darwin keeps with
   users and groups (layout as in Apple's open-source XNU, APSL 2.0). */
#ifndef _CERISE_NTSID_H_
#define _CERISE_NTSID_H_
#include <sys/types.h>
#define KAUTH_NTSID_MAX_AUTHORITIES 16
typedef struct {
	u_int8_t sid_kind;
	u_int8_t sid_authcount;
	u_int8_t sid_authority[6];
	u_int32_t sid_authorities[KAUTH_NTSID_MAX_AUTHORITIES];
} nt_sid_t;
#define KAUTH_NTSID_HDRSIZE 8
#define KAUTH_NTSID_SIZE(_s) (KAUTH_NTSID_HDRSIZE + ((_s)->sid_authcount * sizeof(u_int32_t)))
#endif
