/* cerise: <sys/ioctl.h>. */
#ifndef _CERISE_SYS_IOCTL_H_
#define _CERISE_SYS_IOCTL_H_
#include <sys/cdefs.h>
#include <sys/ioccom.h>
struct winsize {
	unsigned short ws_row;
	unsigned short ws_col;
	unsigned short ws_xpixel;
	unsigned short ws_ypixel;
};
#define FIONREAD 0x4004667fUL
#define FIONBIO 0x8004667eUL
#define FIOCLEX 0x20006601U
#define FIONCLEX 0x20006602U
#define FIOASYNC 0x8004667dUL
#define TIOCGWINSZ 0x40087468UL
#define TIOCSWINSZ 0x80087467UL
#define TIOCSCTTY 0x20007461U
#define TIOCNOTTY 0x20007471U
__BEGIN_DECLS
int ioctl(int, unsigned long, ...);
__END_DECLS
#endif
