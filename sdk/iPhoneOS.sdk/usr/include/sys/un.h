/* cerise: <sys/un.h> (POSIX). */
#ifndef _CERISE_SYS_UN_H_
#define _CERISE_SYS_UN_H_
#include <sys/_types.h>
#include <sys/socket.h>
struct sockaddr_un {
	unsigned char sun_len;
	sa_family_t sun_family;
	char sun_path[104];
};
#define SUN_LEN(su) (sizeof(*(su)) - sizeof((su)->sun_path) + __builtin_strlen((su)->sun_path))
#endif
