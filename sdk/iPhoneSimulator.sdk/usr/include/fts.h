/* cerise: <fts.h>, file hierarchy traversal (fts(3)). Layout and values
   follow Apple's open-source Libc (APSL 2.0), from 4.4BSD. */
#ifndef _CERISE_FTS_H_
#define _CERISE_FTS_H_
#include <sys/cdefs.h>
#include <sys/types.h>
#include <sys/stat.h>

typedef struct {
	struct _ftsent *fts_cur;
	struct _ftsent *fts_child;
	struct _ftsent **fts_array;
	dev_t fts_dev;
	char *fts_path;
	int fts_rfd;
	int fts_pathlen;
	int fts_nitems;
	union {
		int (*fts_compar)(const void *, const void *);
#ifdef __BLOCKS__
		int (^fts_compar_b)(const void *, const void *);
#endif
	};
#define FTS_COMFOLLOW 0x001
#define FTS_LOGICAL 0x002
#define FTS_NOCHDIR 0x004
#define FTS_NOSTAT 0x008
#define FTS_PHYSICAL 0x010
#define FTS_SEEDOT 0x020
#define FTS_XDEV 0x040
#define FTS_WHITEOUT 0x080
#define FTS_COMFOLLOWDIR 0x400
#define FTS_NOSTAT_TYPE 0x800
#define FTS_OPTIONMASK 0xcff
#define FTS_NAMEONLY 0x100
#define FTS_STOP 0x200
	int fts_options;
} FTS;

typedef struct _ftsent {
	struct _ftsent *fts_cycle;
	struct _ftsent *fts_parent;
	struct _ftsent *fts_link;
	long fts_number;
	void *fts_pointer;
	char *fts_accpath;
	char *fts_path;
	int fts_errno;
	int fts_symfd;
	unsigned short fts_pathlen;
	unsigned short fts_namelen;
	ino_t fts_ino;
	dev_t fts_dev;
	nlink_t fts_nlink;
#define FTS_ROOTPARENTLEVEL -1
#define FTS_ROOTLEVEL 0
#define FTS_MAXLEVEL 0x7fffffff
	short fts_level;
#define FTS_D 1
#define FTS_DC 2
#define FTS_DEFAULT 3
#define FTS_DNR 4
#define FTS_DOT 5
#define FTS_DP 6
#define FTS_ERR 7
#define FTS_F 8
#define FTS_INIT 9
#define FTS_NS 10
#define FTS_NSOK 11
#define FTS_SL 12
#define FTS_SLNONE 13
#define FTS_W 14
	unsigned short fts_info;
#define FTS_DONTCHDIR 0x01
#define FTS_SYMFOLLOW 0x02
#define FTS_ISW 0x04
#define FTS_CHDIRFD 0x08
	unsigned short fts_flags;
#define FTS_AGAIN 1
#define FTS_FOLLOW 2
#define FTS_NOINSTR 3
#define FTS_SKIP 4
	unsigned short fts_instr;
	struct stat *fts_statp;
	char fts_name[1];
} FTSENT;

__BEGIN_DECLS
FTSENT *fts_children(FTS *, int) __DARWIN_INODE64(fts_children);
int fts_close(FTS *) __DARWIN_INODE64(fts_close);
FTS *fts_open(char * const *, int, int (*)(const FTSENT **, const FTSENT **)) __DARWIN_INODE64(fts_open);
#ifdef __BLOCKS__
FTS *fts_open_b(char * const *, int, int (^)(const FTSENT **, const FTSENT **)) __DARWIN_INODE64(fts_open_b);
#endif
FTSENT *fts_read(FTS *) __DARWIN_INODE64(fts_read);
int fts_set(FTS *, FTSENT *, int) __DARWIN_INODE64(fts_set);
__END_DECLS
#endif
