/* cerise: os_log, unified logging.
 *
 * Written from Apple's public os_log documentation (developer.apple.com/
 * documentation/os/logging) and clang's documentation of
 * __builtin_os_log_format.
 */
#ifndef _CERISE_OS_LOG_H_
#define _CERISE_OS_LOG_H_
#include <sys/cdefs.h>
#include <stdbool.h>
#include <stdint.h>
#include <os/object.h>
#include <os/trace_base.h>

__BEGIN_DECLS

/* A log handle: a subsystem and a category. */
OS_OBJECT_DECL_CLASS(os_log);

/* An enum with uint8_t as its type, as on iOS: Swift imports it as
   OSLogType (os.apinotes) and the os overlay names its values. */
OS_ENUM(os_log_type, uint8_t,
	OS_LOG_TYPE_DEFAULT = 0x00,
	OS_LOG_TYPE_INFO = 0x01,
	OS_LOG_TYPE_DEBUG = 0x02,
	OS_LOG_TYPE_ERROR = 0x10,
	OS_LOG_TYPE_FAULT = 0x11,
);

/* Categories with a meaning to the system and to Instruments. */
#define OS_LOG_CATEGORY_POINTS_OF_INTEREST "PointsOfInterest"
#define OS_LOG_CATEGORY_DYNAMIC_TRACING "DynamicTracing"
#define OS_LOG_CATEGORY_DYNAMIC_STACK_TRACING "DynamicStackTracing"

OS_EXPORT struct os_log_s _os_log_default;
OS_EXPORT struct os_log_s _os_log_disabled;

/* The process's default log, and one that discards everything. */
#define OS_LOG_DEFAULT OS_OBJECT_GLOBAL_OBJECT(os_log_t, _os_log_default)
#define OS_LOG_DISABLED OS_OBJECT_GLOBAL_OBJECT(os_log_t, _os_log_disabled)

/* Returns a log for `subsystem` (usually a reverse-DNS name) and
 * `category`. Logs are never freed. */
API_AVAILABLE(ios(10.0), macos(10.12))
OS_EXPORT OS_NOTHROW OS_WARN_RESULT OS_OBJECT_RETURNS_RETAINED
os_log_t os_log_create(const char *subsystem, const char *category);

/* Whether messages of `type` sent to `log` are recorded right now. */
API_AVAILABLE(ios(10.0), macos(10.12))
OS_EXPORT OS_NOTHROW OS_WARN_RESULT
bool os_log_type_enabled(os_log_t log, os_log_type_t type);

/* What the logging macros call: the image the call is in, the log, the
 * type, the format, and the arguments packed by __builtin_os_log_format. */
API_AVAILABLE(ios(10.0), macos(10.12))
OS_EXPORT OS_NOTHROW
void _os_log_impl(void *dso, os_log_t log, os_log_type_t type,
	const char *format, uint8_t *buf, uint32_t size);

extern void *__dso_handle;

#define os_log_with_type(log, type, format, ...) __extension__({ \
	os_log_t _os_log = (log); \
	os_log_type_t _os_type = (type); \
	if (os_log_type_enabled(_os_log, _os_type)) { \
		OS_LOG_CALL_WITH_FORMAT(_os_log_send, format, ##__VA_ARGS__); \
	} \
})
#define _os_log_send(fmt, buf, size) \
	_os_log_impl(&__dso_handle, _os_log, _os_type, fmt, buf, size)

#define os_log(log, format, ...) \
	os_log_with_type(log, OS_LOG_TYPE_DEFAULT, format, ##__VA_ARGS__)
#define os_log_info(log, format, ...) \
	os_log_with_type(log, OS_LOG_TYPE_INFO, format, ##__VA_ARGS__)
#define os_log_debug(log, format, ...) \
	os_log_with_type(log, OS_LOG_TYPE_DEBUG, format, ##__VA_ARGS__)
#define os_log_error(log, format, ...) \
	os_log_with_type(log, OS_LOG_TYPE_ERROR, format, ##__VA_ARGS__)
#define os_log_fault(log, format, ...) \
	os_log_with_type(log, OS_LOG_TYPE_FAULT, format, ##__VA_ARGS__)

__END_DECLS

#endif
