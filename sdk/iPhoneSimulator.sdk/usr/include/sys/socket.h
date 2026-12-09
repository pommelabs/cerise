/* cerise: <sys/socket.h> (POSIX, BSD layouts). */
#ifndef _CERISE_SYS_SOCKET_H_
#define _CERISE_SYS_SOCKET_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <machine/endian.h>

typedef __socklen_t socklen_t;
typedef __sa_family_t sa_family_t;

#define AF_UNSPEC 0
#define AF_UNIX 1
#define AF_LOCAL 1
#define AF_INET 2
#define AF_INET6 30
#define AF_ROUTE 17
#define AF_LINK 18
#define AF_SYSTEM 32
#define AF_MAX 41
#define PF_UNSPEC 0
#define PF_UNIX 1
#define PF_LOCAL 1
#define PF_INET 2
#define PF_INET6 30
#define PF_ROUTE 17
#define SOCK_STREAM 1
#define SOCK_DGRAM 2
#define SOCK_RAW 3
#define SOCK_RDM 4
#define SOCK_SEQPACKET 5
#define SOL_SOCKET 65535
#define SO_DEBUG 1
#define SO_ACCEPTCONN 2
#define SO_REUSEADDR 4
#define SO_REUSEPORT 0x200
#define SO_KEEPALIVE 8
#define SO_DONTROUTE 16
#define SO_BROADCAST 32
#define SO_USELOOPBACK 64
#define SO_LINGER 128
#define SO_LINGER_SEC 4224
#define SO_OOBINLINE 0x100
#define SO_SNDBUF 4097
#define SO_RCVBUF 4098
#define SO_SNDLOWAT 4099
#define SO_RCVLOWAT 4100
#define SO_SNDTIMEO 4101
#define SO_RCVTIMEO 4102
#define SO_ERROR 4103
#define SO_TYPE 4104
#define SO_NOSIGPIPE 4130
#define SO_NREAD 4128
#define SO_NWRITE 4132
#define SO_TIMESTAMP 0x400
#define MSG_OOB 1
#define MSG_PEEK 2
#define MSG_DONTROUTE 4
#define MSG_EOR 8
#define MSG_TRUNC 16
#define MSG_CTRUNC 32
#define MSG_WAITALL 64
#define MSG_DONTWAIT 128
#define MSG_EOF 0x100
#define MSG_NOSIGNAL 0x80000
#define SHUT_RD 0
#define SHUT_WR 1
#define SHUT_RDWR 2
#define SOMAXCONN 128
#define SOCK_MAXADDRLEN 255 /* longest possible address */
#define SCM_RIGHTS 1
#define SCM_TIMESTAMP 2
#define SCM_CREDS 3
#define SO_NOADDRERR 4131
#define SO_NUMRCVPKT 4370
#define SO_NETSVC_MARKING_LEVEL 4377

struct sockaddr {
	__uint8_t sa_len;
	sa_family_t sa_family;
	char sa_data[14];
};
#define _SS_MAXSIZE 128
struct sockaddr_storage {
	__uint8_t ss_len;
	sa_family_t ss_family;
	char __ss_pad1[6];
	__int64_t __ss_align;
	char __ss_pad2[112];
};
struct linger {
	int l_onoff;
	int l_linger;
};
struct msghdr {
	void *msg_name;
	socklen_t msg_namelen;
	struct iovec *msg_iov;
	int msg_iovlen;
	void *msg_control;
	socklen_t msg_controllen;
	int msg_flags;
};
struct cmsghdr {
	socklen_t cmsg_len;
	int cmsg_level;
	int cmsg_type;
};
#define __CMSG_ALIGN(n) (((n) + sizeof(__uint32_t) - 1) & ~(sizeof(__uint32_t) - 1))
#define CMSG_DATA(cmsg) ((unsigned char *)(cmsg) + __CMSG_ALIGN(sizeof(struct cmsghdr)))
#define CMSG_FIRSTHDR(mhdr) ((mhdr)->msg_controllen >= sizeof(struct cmsghdr) ? (struct cmsghdr *)(mhdr)->msg_control : (struct cmsghdr *)0L)
#define CMSG_NXTHDR(mhdr, cmsg) \
	((char *)(cmsg) == (char *)0L ? CMSG_FIRSTHDR(mhdr) : \
	 ((((unsigned char *)(cmsg) + __CMSG_ALIGN((__uint32_t)(cmsg)->cmsg_len) + __CMSG_ALIGN(sizeof(struct cmsghdr))) > \
	   ((unsigned char *)(mhdr)->msg_control + (mhdr)->msg_controllen)) ? (struct cmsghdr *)0L : \
	  (struct cmsghdr *)(void *)((unsigned char *)(cmsg) + __CMSG_ALIGN((__uint32_t)(cmsg)->cmsg_len))))
#define CMSG_SPACE(l) (__CMSG_ALIGN(sizeof(struct cmsghdr)) + __CMSG_ALIGN(l))
#define CMSG_LEN(l) (__CMSG_ALIGN(sizeof(struct cmsghdr)) + (l))

__BEGIN_DECLS
int accept(int, struct sockaddr *__restrict, socklen_t *__restrict);
int bind(int, const struct sockaddr *, socklen_t);
int connect(int, const struct sockaddr *, socklen_t);
int getpeername(int, struct sockaddr *__restrict, socklen_t *__restrict);
int getsockname(int, struct sockaddr *__restrict, socklen_t *__restrict);
int getsockopt(int, int, int, void *__restrict, socklen_t *__restrict);
int listen(int, int);
__ssize_t recv(int, void *, size_t, int);
__ssize_t recvfrom(int, void *, size_t, int, struct sockaddr *__restrict, socklen_t *__restrict);
__ssize_t recvmsg(int, struct msghdr *, int);
__ssize_t send(int, const void *, size_t, int);
__ssize_t sendmsg(int, const struct msghdr *, int);
__ssize_t sendto(int, const void *, size_t, int, const struct sockaddr *, socklen_t);
int setsockopt(int, int, int, const void *, socklen_t);
int shutdown(int, int);
int sockatmark(int);
int socket(int, int, int);
int socketpair(int, int, int, int *);
int sendfile(int, int, off_t, off_t *, void *, int);
void pfctlinput(int, struct sockaddr *);
__END_DECLS
#endif
