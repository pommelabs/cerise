/* cerise: <netinet/tcp.h> socket options. */
#ifndef _CERISE_NETINET_TCP_H_
#define _CERISE_NETINET_TCP_H_
#include <sys/types.h>
#define TCP_NODELAY 1
#define TCP_MAXSEG 2
#define TCP_NOPUSH 4
#define TCP_NOOPT 8
#define TCP_KEEPALIVE 16
#define TCP_CONNECTIONTIMEOUT 32
#define TCP_KEEPINTVL 257
#define TCP_KEEPCNT 258
#define TCP_SENDMOREACKS 259
#define TCP_ENABLE_ECN 260
#define TCP_FASTOPEN 261
#define TCP_NOTSENT_LOWAT 513
#define TCP_CONNECTION_INFO 262
#define TCP_MAXWIN 65535
#define TCP_MAX_WINSHIFT 14
#endif
