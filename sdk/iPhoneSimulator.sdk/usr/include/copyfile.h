/* cerise: <copyfile.h>, file copying with metadata. Flag values measured
   from the iOS SDK. */
#ifndef _COPYFILE_H_
#define _COPYFILE_H_
#include <stdint.h>
#include <sys/cdefs.h>

__BEGIN_DECLS
struct _copyfile_state;
typedef struct _copyfile_state *copyfile_state_t;
typedef unsigned int copyfile_flags_t;

int copyfile(const char *from, const char *to, copyfile_state_t state, copyfile_flags_t flags);
int fcopyfile(int from_fd, int to_fd, copyfile_state_t, copyfile_flags_t flags);
copyfile_state_t copyfile_state_alloc(void);
int copyfile_state_free(copyfile_state_t);
int copyfile_state_get(copyfile_state_t s, uint32_t flag, void *dst);
int copyfile_state_set(copyfile_state_t s, uint32_t flag, const void *src);
__END_DECLS

#define COPYFILE_ACL 1
#define COPYFILE_STAT 2
#define COPYFILE_XATTR 4
#define COPYFILE_DATA 8
#define COPYFILE_SECURITY 3
#define COPYFILE_METADATA 7
#define COPYFILE_ALL 15
#define COPYFILE_RECURSIVE 0x8000
#define COPYFILE_EXCL 0x20000
#define COPYFILE_NOFOLLOW 0xc0000
#define COPYFILE_MOVE 0x100000
#define COPYFILE_UNLINK 0x200000
#define COPYFILE_CLONE 0x1000000
#define COPYFILE_CLONE_FORCE 0x2000000
#endif
