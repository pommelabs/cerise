/* cerise: os_signpost, marking intervals and events for Instruments.
 *
 * Written from Apple's public os_signpost documentation (developer.apple.com/
 * documentation/os/logging/recording_performance_data).
 */
#ifndef _CERISE_OS_SIGNPOST_H_
#define _CERISE_OS_SIGNPOST_H_
#include <os/log.h>

__BEGIN_DECLS

/* Tells apart overlapping intervals that share a log and a name. */
typedef uint64_t os_signpost_id_t;
#define OS_SIGNPOST_ID_NULL ((os_signpost_id_t)0)
#define OS_SIGNPOST_ID_INVALID ((os_signpost_id_t)~0ULL)
#define OS_SIGNPOST_ID_EXCLUSIVE ((os_signpost_id_t)0xEEEEB0B5B2B2EEEEULL)

typedef uint8_t os_signpost_type_t;
#define OS_SIGNPOST_EVENT          ((os_signpost_type_t)0x00)
#define OS_SIGNPOST_INTERVAL_BEGIN ((os_signpost_type_t)0x01)
#define OS_SIGNPOST_INTERVAL_END   ((os_signpost_type_t)0x02)

/* A new identifier, unique within the process. */
API_AVAILABLE(ios(12.0), macos(10.14))
OS_EXPORT OS_NOTHROW OS_WARN_RESULT
os_signpost_id_t os_signpost_id_generate(os_log_t log);

/* An identifier derived from a pointer, so code holding the same object
 * gets the same identifier. */
API_AVAILABLE(ios(12.0), macos(10.14))
OS_EXPORT OS_NOTHROW OS_WARN_RESULT
os_signpost_id_t os_signpost_id_make_with_pointer(os_log_t log, const void *ptr);

/* Whether signposts sent to `log` are recorded right now. */
API_AVAILABLE(ios(12.0), macos(10.14))
OS_EXPORT OS_NOTHROW OS_WARN_RESULT
bool os_signpost_enabled(os_log_t log);

/* What the signpost macros call. */
API_AVAILABLE(ios(12.0), macos(10.14))
OS_EXPORT OS_NOTHROW
void _os_signpost_emit_with_name_impl(void *dso, os_log_t log,
	os_signpost_type_t type, os_signpost_id_t spid, const char *name,
	const char *format, uint8_t *buf, uint32_t size);

#define _os_signpost_send(fmt, buf, size) \
	_os_signpost_emit_with_name_impl(&__dso_handle, _os_sp_log, _os_sp_type, \
		_os_sp_id, _os_sp_name, fmt, buf, size)

/* `name` must be a string literal, and so must the format, if given. */
#define os_signpost_emit_with_type(log, type, spid, name, ...) __extension__({ \
	os_log_t _os_sp_log = (log); \
	os_signpost_type_t _os_sp_type = (type); \
	os_signpost_id_t _os_sp_id = (spid); \
	if (_os_sp_id != OS_SIGNPOST_ID_NULL && _os_sp_id != OS_SIGNPOST_ID_INVALID && \
	    os_signpost_enabled(_os_sp_log)) { \
		OS_LOG_STRING(_os_sp_name, name); \
		OS_LOG_CALL_WITH_FORMAT(_os_signpost_send, "" __VA_ARGS__); \
	} \
})

#define os_signpost_event_emit(log, event_id, name, ...) \
	os_signpost_emit_with_type(log, OS_SIGNPOST_EVENT, event_id, name, ##__VA_ARGS__)
#define os_signpost_interval_begin(log, interval_id, name, ...) \
	os_signpost_emit_with_type(log, OS_SIGNPOST_INTERVAL_BEGIN, interval_id, name, ##__VA_ARGS__)
#define os_signpost_interval_end(log, interval_id, name, ...) \
	os_signpost_emit_with_type(log, OS_SIGNPOST_INTERVAL_END, interval_id, name, ##__VA_ARGS__)

__END_DECLS

#endif
