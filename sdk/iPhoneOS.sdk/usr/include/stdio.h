/* cerise: <stdio.h> (C17 7.21, POSIX). FILE is opaque. */
#ifndef _CERISE_STDIO_H_
#define _CERISE_STDIO_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#define __need_size_t
#define __need_NULL
#include <stddef.h>
#include <stdarg.h>

typedef __int64_t fpos_t;
#ifndef _CERISE_FILE_T
#define _CERISE_FILE_T
typedef struct __sFILE FILE;
#endif
/* The 4.4BSD stdio layout that iOS's FILE has. Code doesn't read the fields,
 * but a complete type lets Swift import FILE as a struct, so stdin is an
 * UnsafeMutablePointer<FILE> as on iOS. */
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
    fpos_t (*_seek)(void *, fpos_t, int);
    int (*_write)(void *, const char *, int);
    struct __sbuf _ub;
    struct __sFILEX *_extra;
    int _ur;
    unsigned char _ubuf[3];
    unsigned char _nbuf[1];
    struct __sbuf _lb;
    int _blksize;
    fpos_t _offset;
};
#ifndef _CERISE_OFF_T
#define _CERISE_OFF_T
typedef __off_t off_t;
#endif
#ifndef _CERISE_SSIZE_T
#define _CERISE_SSIZE_T
typedef __ssize_t ssize_t;
#endif

#define BUFSIZ 0x400
#define EOF (-1)
#define FOPEN_MAX 20
#define FILENAME_MAX 0x400
#define L_tmpnam 0x400
#define TMP_MAX 0x1269ae40
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#define _IOFBF 0
#define _IOLBF 1
#define _IONBF 2
#define L_ctermid 0x400
#define RENAME_SECLUDE 1
#define RENAME_SWAP 2
#define RENAME_EXCL 4
#define P_tmpdir "/var/tmp/"

__BEGIN_DECLS
extern FILE *__stdinp;
extern FILE *__stdoutp;
extern FILE *__stderrp;
__END_DECLS
#define stdin __stdinp
#define stdout __stdoutp
#define stderr __stderrp

__BEGIN_DECLS
void clearerr(FILE *);
int fclose(FILE *);
int feof(FILE *);
int ferror(FILE *);
int fflush(FILE *);
int fgetc(FILE *);
int fgetpos(FILE *__restrict, fpos_t *);
char *fgets(char *__restrict, int, FILE *);
FILE *fopen(const char *__restrict, const char *__restrict);
int fprintf(FILE *__restrict, const char *__restrict, ...) __printflike(2, 3);
int fputc(int, FILE *);
int fputs(const char *__restrict, FILE *__restrict);
size_t fread(void *__restrict, size_t, size_t, FILE *__restrict);
FILE *freopen(const char *__restrict, const char *__restrict, FILE *__restrict);
int fscanf(FILE *__restrict, const char *__restrict, ...) __scanflike(2, 3);
int fseek(FILE *, long, int);
int fsetpos(FILE *, const fpos_t *);
long ftell(FILE *);
size_t fwrite(const void *__restrict, size_t, size_t, FILE *__restrict);
int getc(FILE *);
int getchar(void);
char *gets(char *);
void perror(const char *) __cold;
int printf(const char *__restrict, ...) __printflike(1, 2);
int putc(int, FILE *);
int putchar(int);
int puts(const char *);
int remove(const char *);
int rename(const char *, const char *);
void rewind(FILE *);
int scanf(const char *__restrict, ...) __scanflike(1, 2);
void setbuf(FILE *__restrict, char *__restrict);
int setvbuf(FILE *__restrict, char *__restrict, int, size_t);
int sprintf(char *__restrict, const char *__restrict, ...) __printflike(2, 3);
int sscanf(const char *__restrict, const char *__restrict, ...) __scanflike(2, 3);
FILE *tmpfile(void);
char *tmpnam(char *);
int ungetc(int, FILE *);
int vfprintf(FILE *__restrict, const char *__restrict, va_list) __printflike(2, 0);
int vprintf(const char *__restrict, va_list) __printflike(1, 0);
int vsprintf(char *__restrict, const char *__restrict, va_list) __printflike(2, 0);
int snprintf(char *__restrict, size_t, const char *__restrict, ...) __printflike(3, 4);
int vfscanf(FILE *__restrict, const char *__restrict, va_list) __scanflike(2, 0);
int vscanf(const char *__restrict, va_list) __scanflike(1, 0);
int vsnprintf(char *__restrict, size_t, const char *__restrict, va_list) __printflike(3, 0);
int vsscanf(const char *__restrict, const char *__restrict, va_list) __scanflike(2, 0);

/* POSIX */
char *ctermid(char *);
FILE *fdopen(int, const char *);
int fileno(FILE *);
int pclose(FILE *);
FILE *popen(const char *, const char *);
int __srget(FILE *);
int __swbuf(int, FILE *);
int getc_unlocked(FILE *);
int getchar_unlocked(void);
int putc_unlocked(int, FILE *);
int putchar_unlocked(int);
void flockfile(FILE *);
int ftrylockfile(FILE *);
void funlockfile(FILE *);
int getw(FILE *);
int putw(int, FILE *);
char *tempnam(const char *, const char *);
int fseeko(FILE *, off_t, int);
off_t ftello(FILE *);
int dprintf(int, const char *__restrict, ...) __printflike(2, 3);
int vdprintf(int, const char *__restrict, va_list) __printflike(2, 0);
ssize_t getdelim(char **__restrict, size_t *__restrict, int, FILE *__restrict);
ssize_t getline(char **__restrict, size_t *__restrict, FILE *__restrict);
FILE *fmemopen(void *__restrict, size_t, const char *__restrict);
FILE *open_memstream(char **, size_t *);
int renameat(int, const char *, int, const char *);
int renamex_np(const char *, const char *, unsigned int);
int renameatx_np(int, const char *, int, const char *, unsigned int);

/* BSD */
int asprintf(char **__restrict, const char *__restrict, ...) __printflike(2, 3);
char *ctermid_r(char *);
char *fgetln(FILE *, size_t *);
const char *fmtcheck(const char *, const char *);
int fpurge(FILE *);
void setbuffer(FILE *, char *, int);
int setlinebuf(FILE *);
int vasprintf(char **__restrict, const char *__restrict, va_list) __printflike(2, 0);
FILE *funopen(const void *, int (*)(void *, char *, int), int (*)(void *, const char *, int),
              fpos_t (*)(void *, fpos_t, int), int (*)(void *));
__END_DECLS
#define getc_unlocked(fp) getc_unlocked(fp)
#endif
