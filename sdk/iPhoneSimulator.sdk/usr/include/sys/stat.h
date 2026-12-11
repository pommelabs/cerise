/* cerise: <sys/stat.h> (POSIX). Layout is iOS's 64-bit-inode stat. */
#ifndef _CERISE_SYS_STAT_H_
#define _CERISE_SYS_STAT_H_
#include <sys/cdefs.h>
#include <sys/types.h>
#include <sys/_timespec.h>

struct stat {
	dev_t st_dev;
	mode_t st_mode;
	nlink_t st_nlink;
	__ino_t st_ino;
	uid_t st_uid;
	gid_t st_gid;
	dev_t st_rdev;
	struct timespec st_atimespec;
	struct timespec st_mtimespec;
	struct timespec st_ctimespec;
	struct timespec st_birthtimespec;
	off_t st_size;
	blkcnt_t st_blocks;
	blksize_t st_blksize;
	__uint32_t st_flags;
	__uint32_t st_gen;
	__int32_t st_lspare;
	__int64_t st_qspare[2];
};
#define st_atime st_atimespec.tv_sec
#define st_mtime st_mtimespec.tv_sec
#define st_ctime st_ctimespec.tv_sec
#define st_birthtime st_birthtimespec.tv_sec
#define st_atim st_atimespec
#define st_mtim st_mtimespec
#define st_ctim st_ctimespec
#define st_birthtim st_birthtimespec

/* The Darwin Swift overlay declares these as mode_t, as Apple's does; it
   can't shadow a macro from another module, so Swift doesn't see these. */
#ifndef __swift__
#define S_IFMT 61440
#define S_IFIFO 0x1000
#define S_IFCHR 0x2000
#define S_IFDIR 0x4000
#define S_IFBLK 24576
#define S_IFREG 0x8000
#define S_IFLNK 40960
#define S_IFSOCK 49152
#define S_IFWHT 57344
#define S_ISUID 0x800
#define S_ISGID 0x400
#define S_ISVTX 0x200
#define S_IRWXU 448
#define S_IRUSR 0x100
#define S_IWUSR 128
#define S_IXUSR 64
#define S_IRWXG 56
#define S_IRGRP 32
#define S_IWGRP 16
#define S_IXGRP 8
#define S_IRWXO 7
#define S_IROTH 4
#define S_IWOTH 2
#define S_IXOTH 1
#define S_IREAD 0x100
#define S_IWRITE 128
#define S_IEXEC 64
#endif
#define ACCESSPERMS 511
#define ALLPERMS 4095
#define DEFFILEMODE 438
#define S_BLKSIZE 0x200
#define UTIME_NOW (-1)
#define UTIME_OMIT (-2)
#define UF_NODUMP 1
#define UF_IMMUTABLE 2
#define UF_APPEND 4
#define UF_HIDDEN 0x8000
#define SF_IMMUTABLE 0x20000
#define SF_APPEND 0x40000
#define UF_OPAQUE 0x00000008
#define UF_COMPRESSED 0x00000020
#define UF_TRACKED 0x00000040
#define UF_DATAVAULT 0x00000080
#define UF_SETTABLE 0x0000ffff
#define SF_ARCHIVED 0x00010000
#define SF_RESTRICTED 0x00080000
#define SF_NOUNLINK 0x00100000
#define SF_FIRMLINK 0x00800000
#define SF_DATALESS 0x40000000
#define SF_SUPPORTED 0x009f0000
#define SF_SETTABLE 0x3fff0000

#define S_ISBLK(m) (((m) & S_IFMT) == S_IFBLK)
#define S_ISCHR(m) (((m) & S_IFMT) == S_IFCHR)
#define S_ISDIR(m) (((m) & S_IFMT) == S_IFDIR)
#define S_ISFIFO(m) (((m) & S_IFMT) == S_IFIFO)
#define S_ISREG(m) (((m) & S_IFMT) == S_IFREG)
#define S_ISLNK(m) (((m) & S_IFMT) == S_IFLNK)
#define S_ISSOCK(m) (((m) & S_IFMT) == S_IFSOCK)
#define S_ISWHT(m) (((m) & S_IFMT) == S_IFWHT)
#define S_TYPEISMQ(buf) (0)
#define S_TYPEISSEM(buf) (0)
#define S_TYPEISSHM(buf) (0)

__BEGIN_DECLS
int chmod(const char *, mode_t);
int fchmod(int, mode_t);
int fstat(int, struct stat *);
int lstat(const char *, struct stat *);
int mkdir(const char *, mode_t);
int mkfifo(const char *, mode_t);
int stat(const char *, struct stat *);
int mknod(const char *, mode_t, dev_t);
mode_t umask(mode_t);
int fchmodat(int, const char *, mode_t, int);
int fstatat(int, const char *, struct stat *, int);
int mkdirat(int, const char *, mode_t);
int mkfifoat(int, const char *, mode_t);
int mknodat(int, const char *, mode_t, dev_t);
int futimens(int, const struct timespec[2]);
int utimensat(int, const char *, const struct timespec[2], int);
int chflags(const char *, __uint32_t);
int lchflags(const char *, __uint32_t);
int lchmod(const char *, mode_t);
int fchflags(int, __uint32_t);
struct _filesec;
int chmodx_np(const char *, struct _filesec *);
int fchmodx_np(int, struct _filesec *);
int fstatx_np(int, struct stat *, struct _filesec *) __DARWIN_INODE64(fstatx_np);
int lstatx_np(const char *, struct stat *, struct _filesec *) __DARWIN_INODE64(lstatx_np);
int mkdirx_np(const char *, struct _filesec *);
int mkfifox_np(const char *, struct _filesec *);
int statx_np(const char *, struct stat *, struct _filesec *) __DARWIN_INODE64(statx_np);
__END_DECLS
#endif
