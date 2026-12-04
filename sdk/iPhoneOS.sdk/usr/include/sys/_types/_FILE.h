/* cerise: FILE, with the 4.4BSD stdio layout that iOS's FILE has. In its own
 * header and module so that <stdio.h>, <wchar.h> and <xlocale.h> share one
 * declaration of struct __sFILE: a forward declaration in one module and the
 * definition in another trips an assertion in clang (seen with Swift for
 * Windows' assertions build when module files are loaded eagerly). Code
 * doesn't read the fields, but a complete type lets Swift import FILE as a
 * struct, so stdin is an UnsafeMutablePointer<FILE> as on iOS. */
#ifndef _CERISE_SYS__TYPES__FILE_H_
#define _CERISE_SYS__TYPES__FILE_H_
#include <sys/_types.h>

struct __sbuf {
    unsigned char *_base;
    int _size;
};
struct __sFILEX;
struct __sFILE {
    unsigned char *_p;
    int _r;
    int _w;
    short _flags;
    short _file;
    struct __sbuf _bf;
    int _lbfsize;
    void *_cookie;
    int (*_close)(void *);
    int (*_read)(void *, char *, int);
    __int64_t (*_seek)(void *, __int64_t, int);
    int (*_write)(void *, const char *, int);
    struct __sbuf _ub;
    struct __sFILEX *_extra;
    int _ur;
    unsigned char _ubuf[3];
    unsigned char _nbuf[1];
    struct __sbuf _lb;
    int _blksize;
    __int64_t _offset;
};
typedef struct __sFILE FILE;
#endif
