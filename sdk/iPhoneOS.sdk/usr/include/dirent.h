/* cerise: <dirent.h> (POSIX). */
#ifndef _CERISE_DIRENT_H_
#define _CERISE_DIRENT_H_
#include <sys/cdefs.h>
#include <sys/types.h>

#define MAXNAMLEN 255
#define DT_UNKNOWN 0
#define DT_FIFO 1
#define DT_CHR 2
#define DT_DIR 4
#define DT_BLK 6
#define DT_REG 8
#define DT_LNK 10
#define DT_SOCK 12
#define DT_WHT 14
#define __DARWIN_MAXPATHLEN 1024

struct dirent {
	__uint64_t d_ino;
	__uint64_t d_seekoff;
	__uint16_t d_reclen;
	__uint16_t d_namlen;
	__uint8_t d_type;
	char d_name[1024];
};
#define d_fileno d_ino
#define IFTODT(mode) (((mode) & 0170000) >> 12)
#define DTTOIF(dirtype) ((dirtype) << 12)

typedef struct __cerise_dir DIR;
#define DIRBLKSIZ 1024

__BEGIN_DECLS
int alphasort(const struct dirent **, const struct dirent **);
int closedir(DIR *);
int dirfd(DIR *);
DIR *fdopendir(int);
DIR *opendir(const char *);
struct dirent *readdir(DIR *);
int readdir_r(DIR *, struct dirent *, struct dirent **);
void rewinddir(DIR *);
int scandir(const char *, struct dirent ***, int (*)(const struct dirent *),
            int (*)(const struct dirent **, const struct dirent **));
void seekdir(DIR *, long);
long telldir(DIR *);
DIR *__opendir2(const char *, int);
int getdirentries(int, char *, int, long *);
__END_DECLS
#endif
