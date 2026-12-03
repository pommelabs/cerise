/* cerise: <asl.h>, the Apple System Log API (deprecated since iOS 10 in
   favour of os_log). Written from the asl(3) manual page. */
#ifndef _CERISE_ASL_H_
#define _CERISE_ASL_H_
#include <sys/cdefs.h>
#include <stdint.h>
#include <stdarg.h>
#include <Availability.h>

typedef struct __asl_object_s *asl_object_t;
typedef asl_object_t aslclient;
typedef asl_object_t aslmsg;
typedef asl_object_t aslresponse;

#define ASL_LEVEL_EMERG 0
#define ASL_LEVEL_ALERT 1
#define ASL_LEVEL_CRIT 2
#define ASL_LEVEL_ERR 3
#define ASL_LEVEL_WARNING 4
#define ASL_LEVEL_NOTICE 5
#define ASL_LEVEL_INFO 6
#define ASL_LEVEL_DEBUG 7

#define ASL_STRING_EMERG "Emergency"
#define ASL_STRING_ALERT "Alert"
#define ASL_STRING_CRIT "Critical"
#define ASL_STRING_ERR "Error"
#define ASL_STRING_WARNING "Warning"
#define ASL_STRING_NOTICE "Notice"
#define ASL_STRING_INFO "Info"
#define ASL_STRING_DEBUG "Debug"

#define ASL_KEY_TIME "Time"
#define ASL_KEY_HOST "Host"
#define ASL_KEY_SENDER "Sender"
#define ASL_KEY_FACILITY "Facility"
#define ASL_KEY_PID "PID"
#define ASL_KEY_UID "UID"
#define ASL_KEY_GID "GID"
#define ASL_KEY_LEVEL "Level"
#define ASL_KEY_MSG "Message"

#define ASL_OPT_STDERR 0x00000001
#define ASL_OPT_NO_DELAY 0x00000002
#define ASL_OPT_NO_REMOTE 0x00000004

#define ASL_TYPE_MSG 0
#define ASL_TYPE_QUERY 1

#define ASL_FILTER_MASK(level) (1 << (level))
#define ASL_FILTER_MASK_UPTO(level) ((1 << ((level) + 1)) - 1)

__BEGIN_DECLS
aslclient asl_open(const char *ident, const char *facility, uint32_t opts) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
void asl_close(asl_object_t obj) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
asl_object_t asl_new(uint32_t type) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
void asl_free(asl_object_t obj) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
void asl_release(asl_object_t obj) __API_DEPRECATED("Use os_log", ios(7.0, 10.0));
int asl_set(asl_object_t obj, const char *key, const char *value) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
const char *asl_get(asl_object_t obj, const char *key) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_unset(asl_object_t obj, const char *key) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_send(asl_object_t obj, asl_object_t msg) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_log(asl_object_t client, asl_object_t msg, int level, const char *format, ...) __printflike(4, 5) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_vlog(asl_object_t client, asl_object_t msg, int level, const char *format, va_list ap) __printflike(4, 0) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_set_filter(asl_object_t client, int f) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
int asl_add_log_file(asl_object_t client, int descriptor) __API_DEPRECATED("Use os_log", ios(2.0, 10.0));
__END_DECLS
#endif
