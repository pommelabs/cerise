/* cerise: <inttypes.h> (C17 7.8). */
#ifndef _CERISE_INTTYPES_H_
#define _CERISE_INTTYPES_H_
#include <stdint.h>
#include <sys/cdefs.h>

#define __CERISE_PRI64 "ll"
#define __CERISE_PRIPTR "l"
#define __CERISE_PRIMAX "j"

#define PRId8 "hhd"
#define PRIi8 "hhi"
#define PRIo8 "hho"
#define PRIu8 "hhu"
#define PRIx8 "hhx"
#define PRIX8 "hhX"
#define PRId16 "hd"
#define PRIi16 "hi"
#define PRIo16 "ho"
#define PRIu16 "hu"
#define PRIx16 "hx"
#define PRIX16 "hX"
#define PRId32 "d"
#define PRIi32 "i"
#define PRIo32 "o"
#define PRIu32 "u"
#define PRIx32 "x"
#define PRIX32 "X"
#define PRId64 __CERISE_PRI64 "d"
#define PRIi64 __CERISE_PRI64 "i"
#define PRIo64 __CERISE_PRI64 "o"
#define PRIu64 __CERISE_PRI64 "u"
#define PRIx64 __CERISE_PRI64 "x"
#define PRIX64 __CERISE_PRI64 "X"
#define PRIdLEAST8 PRId8
#define PRIiLEAST8 PRIi8
#define PRIoLEAST8 PRIo8
#define PRIuLEAST8 PRIu8
#define PRIxLEAST8 PRIx8
#define PRIXLEAST8 PRIX8
#define PRIdLEAST16 PRId16
#define PRIiLEAST16 PRIi16
#define PRIoLEAST16 PRIo16
#define PRIuLEAST16 PRIu16
#define PRIxLEAST16 PRIx16
#define PRIXLEAST16 PRIX16
#define PRIdLEAST32 PRId32
#define PRIiLEAST32 PRIi32
#define PRIoLEAST32 PRIo32
#define PRIuLEAST32 PRIu32
#define PRIxLEAST32 PRIx32
#define PRIXLEAST32 PRIX32
#define PRIdLEAST64 PRId64
#define PRIiLEAST64 PRIi64
#define PRIoLEAST64 PRIo64
#define PRIuLEAST64 PRIu64
#define PRIxLEAST64 PRIx64
#define PRIXLEAST64 PRIX64
#define PRIdFAST8 PRId8
#define PRIiFAST8 PRIi8
#define PRIoFAST8 PRIo8
#define PRIuFAST8 PRIu8
#define PRIxFAST8 PRIx8
#define PRIXFAST8 PRIX8
#define PRIdFAST16 PRId16
#define PRIiFAST16 PRIi16
#define PRIoFAST16 PRIo16
#define PRIuFAST16 PRIu16
#define PRIxFAST16 PRIx16
#define PRIXFAST16 PRIX16
#define PRIdFAST32 PRId32
#define PRIiFAST32 PRIi32
#define PRIoFAST32 PRIo32
#define PRIuFAST32 PRIu32
#define PRIxFAST32 PRIx32
#define PRIXFAST32 PRIX32
#define PRIdFAST64 PRId64
#define PRIiFAST64 PRIi64
#define PRIoFAST64 PRIo64
#define PRIuFAST64 PRIu64
#define PRIxFAST64 PRIx64
#define PRIXFAST64 PRIX64
#define PRIdPTR __CERISE_PRIPTR "d"
#define PRIiPTR __CERISE_PRIPTR "i"
#define PRIoPTR __CERISE_PRIPTR "o"
#define PRIuPTR __CERISE_PRIPTR "u"
#define PRIxPTR __CERISE_PRIPTR "x"
#define PRIXPTR __CERISE_PRIPTR "X"
#define PRIdMAX __CERISE_PRIMAX "d"
#define PRIiMAX __CERISE_PRIMAX "i"
#define PRIoMAX __CERISE_PRIMAX "o"
#define PRIuMAX __CERISE_PRIMAX "u"
#define PRIxMAX __CERISE_PRIMAX "x"
#define PRIXMAX __CERISE_PRIMAX "X"

#define SCNd8 "hhd"
#define SCNi8 "hhi"
#define SCNo8 "hho"
#define SCNu8 "hhu"
#define SCNx8 "hhx"
#define SCNd16 "hd"
#define SCNi16 "hi"
#define SCNo16 "ho"
#define SCNu16 "hu"
#define SCNx16 "hx"
#define SCNd32 "d"
#define SCNi32 "i"
#define SCNo32 "o"
#define SCNu32 "u"
#define SCNx32 "x"
#define SCNd64 __CERISE_PRI64 "d"
#define SCNi64 __CERISE_PRI64 "i"
#define SCNo64 __CERISE_PRI64 "o"
#define SCNu64 __CERISE_PRI64 "u"
#define SCNx64 __CERISE_PRI64 "x"
#define SCNdLEAST8 SCNd8
#define SCNuLEAST8 SCNu8
#define SCNdLEAST16 SCNd16
#define SCNuLEAST16 SCNu16
#define SCNdLEAST32 SCNd32
#define SCNuLEAST32 SCNu32
#define SCNdLEAST64 SCNd64
#define SCNuLEAST64 SCNu64
#define SCNdFAST8 SCNd8
#define SCNuFAST8 SCNu8
#define SCNdFAST16 SCNd16
#define SCNuFAST16 SCNu16
#define SCNdFAST32 SCNd32
#define SCNuFAST32 SCNu32
#define SCNdFAST64 SCNd64
#define SCNuFAST64 SCNu64
#define SCNdPTR __CERISE_PRIPTR "d"
#define SCNiPTR __CERISE_PRIPTR "i"
#define SCNoPTR __CERISE_PRIPTR "o"
#define SCNuPTR __CERISE_PRIPTR "u"
#define SCNxPTR __CERISE_PRIPTR "x"
#define SCNdMAX __CERISE_PRIMAX "d"
#define SCNiMAX __CERISE_PRIMAX "i"
#define SCNoMAX __CERISE_PRIMAX "o"
#define SCNuMAX __CERISE_PRIMAX "u"
#define SCNxMAX __CERISE_PRIMAX "x"

#ifndef __cplusplus
#ifndef _WCHAR_T_DEFINED_CERISE
#define _WCHAR_T_DEFINED_CERISE
typedef __wchar_t wchar_t;
#endif
#endif

typedef struct { intmax_t quot; intmax_t rem; } imaxdiv_t;

__BEGIN_DECLS
intmax_t imaxabs(intmax_t);
imaxdiv_t imaxdiv(intmax_t, intmax_t);
intmax_t strtoimax(const char *__restrict, char **__restrict, int);
uintmax_t strtoumax(const char *__restrict, char **__restrict, int);
intmax_t wcstoimax(const __wchar_t *__restrict, __wchar_t **__restrict, int);
uintmax_t wcstoumax(const __wchar_t *__restrict, __wchar_t **__restrict, int);
__END_DECLS
#endif
