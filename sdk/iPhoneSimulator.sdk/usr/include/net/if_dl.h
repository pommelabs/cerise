/* cerise: <net/if_dl.h>, link-level socket addresses (BSD), as
 * getifaddrs(3) returns for AF_LINK.
 *
 * Written from the BSD sockaddr_dl(4) layout, as documented in
 * FreeBSD's and Darwin's public open-source net/if_dl.h.
 */
#ifndef _CERISE_NET_IF_DL_H_
#define _CERISE_NET_IF_DL_H_
#include <sys/cdefs.h>
#include <sys/types.h>

struct sockaddr_dl {
	u_char sdl_len;
	u_char sdl_family;
	u_short sdl_index;
	u_char sdl_type;
	u_char sdl_nlen;
	u_char sdl_alen;
	u_char sdl_slen;
	char sdl_data[12];
};

#define LLADDR(s) ((caddr_t)((s)->sdl_data + (s)->sdl_nlen))
#define CLLADDR(s) ((const char *)((s)->sdl_data + (s)->sdl_nlen))

__BEGIN_DECLS
void link_addr(const char *, struct sockaddr_dl *);
char *link_ntoa(const struct sockaddr_dl *);
__END_DECLS
#endif
