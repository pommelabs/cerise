/* cerise: <runetype.h>, the 4.4BSD rune locale tables. Layout measured from
   the iOS SDK. */
#ifndef _RUNETYPE_H_
#define _RUNETYPE_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#include <stddef.h>

#define _CACHED_RUNES (1 << 8)
#define _CRMASK (~(_CACHED_RUNES - 1))

#ifndef _RUNE_T
#define _RUNE_T
typedef __rune_t rune_t;
#endif

typedef struct {
    __rune_t __min;
    __rune_t __max;
    __rune_t __map;
    __uint32_t *__types;
} _RuneEntry;

typedef struct {
    int __nranges;
    _RuneEntry *__ranges;
} _RuneRange;

typedef struct {
    char __name[14];
    __uint32_t __mask;
} _RuneCharClass;

typedef struct {
    char __magic[8];
    char __encoding[32];
    __rune_t (*__sgetrune)(const char *, size_t, char const **);
    int (*__sputrune)(__rune_t, char *, size_t, char **);
    __rune_t __invalid_rune;
    __uint32_t __runetype[_CACHED_RUNES];
    __rune_t __maplower[_CACHED_RUNES];
    __rune_t __mapupper[_CACHED_RUNES];
    _RuneRange __runetype_ext;
    _RuneRange __maplower_ext;
    _RuneRange __mapupper_ext;
    void *__variable;
    int __variable_len;
    int __ncharclasses;
    _RuneCharClass *__charclasses;
} _RuneLocale;

__BEGIN_DECLS
extern _RuneLocale _DefaultRuneLocale;
extern _RuneLocale *_CurrentRuneLocale;
__END_DECLS
#endif
