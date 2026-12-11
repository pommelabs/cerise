/* cerise: <fcntl.h> (POSIX). */
#ifndef _CERISE_FCNTL_H_
#define _CERISE_FCNTL_H_
#include <sys/cdefs.h>
#include <sys/types.h>

/* File type and mode bits, which POSIX has <fcntl.h> define too: they
   come from <sys/stat.h>, so each macro has one definition. */
#include <sys/stat.h>

#define O_RDONLY 0
#define O_WRONLY 1
#define O_RDWR 2
#define O_ACCMODE 3
#define O_NONBLOCK 4
#define O_APPEND 8
#define O_CREAT 0x200
#define O_TRUNC 0x400
#define O_EXCL 0x800
#define O_NOCTTY 0x20000
#define O_CLOEXEC 0x1000000
#define O_DIRECTORY 0x100000
#define O_NOFOLLOW 0x100
#define O_SYNC 128
#define O_DSYNC 0x400000
#define O_SHLOCK 16
#define O_EXLOCK 32
#define O_EVTONLY 0x8000
#define O_SYMLINK 0x200000
#define O_NDELAY 4
#define O_FSYNC 128
#define O_ASYNC 64
#define O_NOFOLLOW_ANY 0x20000000
#define O_EXEC 0x40000000
#define O_SEARCH 0x40100000
#define F_DUPFD 0
#define F_DUPFD_CLOEXEC 67
#define F_GETFD 1
#define F_SETFD 2
#define F_GETFL 3
#define F_SETFL 4
#define F_GETLK 7
#define F_SETLK 8
#define F_SETLKW 9
#define F_GETOWN 5
#define F_SETOWN 6
#define F_FULLFSYNC 51
#define F_NOCACHE 48
#define F_GETPATH 50
#define F_RDAHEAD 45
#define F_PREALLOCATE 42
#define F_GETPROTECTIONCLASS 63
#define F_SETPROTECTIONCLASS 64
#define F_PUNCHHOLE 99
#define F_ALLOCATECONTIG 0x00000002
#define F_ALLOCATEALL 0x00000004
#define F_ALLOCATEPERSIST 0x00000008
#define F_PEOFPOSMODE 3
#define F_VOLPOSMODE 4
#define F_BARRIERFSYNC 85
#define F_RDLCK 1
#define F_UNLCK 2
#define F_WRLCK 3
#define FD_CLOEXEC 1
#define AT_FDCWD (-2)
#define AT_EACCESS 16
#define AT_SYMLINK_NOFOLLOW 32
#define AT_SYMLINK_FOLLOW 64
#define AT_REMOVEDIR 128
#define AT_REALDEV 0x0200
#define AT_FDONLY 0x0400
#define AT_SYMLINK_NOFOLLOW_ANY 0x0800
#define AT_RESOLVE_BENEATH 0x2000
#define AT_NODELETEBUSY 0x4000
#define LOCK_SH 1
#define LOCK_EX 2
#define LOCK_NB 4
#define LOCK_UN 8
#define FREAD 0x0001
#define FWRITE 0x0002

typedef struct fstore {
	unsigned int fst_flags;
	int fst_posmode;
	off_t fst_offset;
	off_t fst_length;
	off_t fst_bytesalloc;
} fstore_t;

typedef struct fpunchhole {
	unsigned int fp_flags;
	unsigned int reserved;
	off_t fp_offset;
	off_t fp_length;
} fpunchhole_t;

struct flock {
	off_t l_start;
	off_t l_len;
	pid_t l_pid;
	short l_type;
	short l_whence;
};

struct _filesec;
typedef struct _filesec *filesec_t;
typedef enum {
	FILESEC_OWNER = 1,
	FILESEC_GROUP = 2,
	FILESEC_UUID = 3,
	FILESEC_MODE = 4,
	FILESEC_ACL = 5,
	FILESEC_GRPUUID = 6,
	FILESEC_ACL_RAW = 100,
	FILESEC_ACL_ALLOCSIZE = 101
} filesec_property_t;
#define FILESEC_GUID FILESEC_UUID
#define _FILESEC_UNSET_PROPERTY ((void *)0)
#define _FILESEC_REMOVE_ACL ((void *)1)

__BEGIN_DECLS
int open(const char *, int, ...);
int openat(int, const char *, int, ...);
int creat(const char *, mode_t);
int fcntl(int, int, ...);
int openx_np(const char *, int, filesec_t);
int open_dprotected_np(const char *, int, int, int, ...);
int flock(int, int);
filesec_t filesec_init(void);
filesec_t filesec_dup(filesec_t);
void filesec_free(filesec_t);
int filesec_get_property(filesec_t, filesec_property_t, void *);
int filesec_query_property(filesec_t, filesec_property_t, int *);
int filesec_set_property(filesec_t, filesec_property_t, const void *);
int filesec_unset_property(filesec_t, filesec_property_t);
__END_DECLS
#endif
