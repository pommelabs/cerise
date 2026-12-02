/* cerise: shared definitions for os_log and os_signpost.
 *
 * Written from Apple's public os_log documentation, and clang's documentation
 * of __builtin_os_log_format, which packs a log call's arguments into the
 * buffer the logging functions take.
 */
#ifndef _CERISE_OS_TRACE_BASE_H_
#define _CERISE_OS_TRACE_BASE_H_
#include <Availability.h>
#include <os/base.h>

/* Unified logging and signposts reached their current form in iOS 13
 * (macOS 10.15); code checks this before using os_signpost. */
#if (defined(__IPHONE_OS_VERSION_MIN_REQUIRED) && __IPHONE_OS_VERSION_MIN_REQUIRED >= 130000) || \
    (defined(__MAC_OS_X_VERSION_MIN_REQUIRED) && __MAC_OS_X_VERSION_MIN_REQUIRED >= 101500)
#define OS_LOG_TARGET_HAS_10_15_FEATURES 1
#else
#define OS_LOG_TARGET_HAS_10_15_FEATURES 0
#endif

/* Format strings and signpost names live in their own section, where the
 * logging system reads them from the binary. */
#define OS_LOG_STRING(var, str) \
	__attribute__((__section__("__TEXT,__oslogstring,cstring_literals"))) \
	static const char var[] = str

/* Packs the arguments of a log call and passes them to `call`, which is
 * called as call(format, buffer, size). The format must be a literal. */
#define OS_LOG_CALL_WITH_FORMAT(call, fmt, ...) __extension__({ \
	OS_LOG_STRING(_os_fmt, fmt); \
	__attribute__((__aligned__(16))) unsigned char \
		_os_buf[__builtin_os_log_format_buffer_size(fmt, ##__VA_ARGS__)]; \
	__builtin_os_log_format(_os_buf, fmt, ##__VA_ARGS__); \
	call(_os_fmt, _os_buf, (unsigned int)sizeof(_os_buf)); \
})

#endif
