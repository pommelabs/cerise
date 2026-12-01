/* cerise: <ctype.h> (C17 7.4). The class bits are the values libc++'s
   std::ctype_base uses on iOS. */
#ifndef _CERISE_CTYPE_H_
#define _CERISE_CTYPE_H_
#include <sys/cdefs.h>
#include <runetype.h>

#define _CTYPE_A 0x100L
#define _CTYPE_C 0x200L
#define _CTYPE_D 0x400L
#define _CTYPE_G 0x800L
#define _CTYPE_L 0x1000L
#define _CTYPE_P 0x2000L
#define _CTYPE_S 0x4000L
#define _CTYPE_U 0x8000L
#define _CTYPE_X 0x10000L
#define _CTYPE_B 0x20000L
#define _CTYPE_R 0x40000L
#define _CTYPE_I 0x80000L
#define _CTYPE_T 0x100000L
#define _CTYPE_Q 0x200000L
#define _CTYPE_SW0 0x20000000L
#define _CTYPE_SW1 0x40000000L
#define _CTYPE_SW2 0x80000000L
#define _CTYPE_SW3 0xc0000000L
#define _CTYPE_SWM 0xe0000000L
#define _CTYPE_SWS 30
#define _CACHED_RUNES 0x100
#define _CRMASK (-256)

__BEGIN_DECLS
int isalnum(int);
int isalpha(int);
int isblank(int);
int iscntrl(int);
int isdigit(int);
int isgraph(int);
int islower(int);
int isprint(int);
int ispunct(int);
int isspace(int);
int isupper(int);
int isxdigit(int);
int tolower(int);
int toupper(int);
int isascii(int);
int toascii(int);
int digittoint(int);
int ishexnumber(int);
int isideogram(int);
int isnumber(int);
int isphonogram(int);
int isrune(int);
int isspecial(int);
__END_DECLS
#define _tolower(c) tolower(c)
#define _toupper(c) toupper(c)
#endif
