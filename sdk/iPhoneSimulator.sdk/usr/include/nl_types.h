/* cerise: <nl_types.h> (POSIX message catalogs). */
#ifndef _CERISE_NL_TYPES_H_
#define _CERISE_NL_TYPES_H_
#include <sys/cdefs.h>
#define NL_SETD 1
#define NL_CAT_LOCALE 1
typedef struct __nl_cat_d *nl_catd;
typedef int nl_item;
__BEGIN_DECLS
nl_catd catopen(const char *, int);
char *catgets(nl_catd, int, int, const char *);
int catclose(nl_catd);
__END_DECLS
#endif
