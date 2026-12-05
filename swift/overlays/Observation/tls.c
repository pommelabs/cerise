/* cerise: the thread-local slot Observation's tracking uses
   (stdlib/public/Observation/Sources/Observation/ThreadLocal.swift calls
   these). The Swift project's ThreadLocal.cpp keeps it in one of the
   runtime's reserved thread-specific keys; this keeps it in an ordinary
   pthread key. */
#include <pthread.h>

static pthread_key_t key;
static pthread_once_t once = PTHREAD_ONCE_INIT;

static void make_key(void) { pthread_key_create(&key, 0); }

__attribute__((swiftcall, visibility("hidden")))
void *_swift_observation_tls_get(void) {
  pthread_once(&once, make_key);
  return pthread_getspecific(key);
}

__attribute__((swiftcall, visibility("hidden")))
void _swift_observation_tls_set(void *value) {
  pthread_once(&once, make_key);
  pthread_setspecific(key, value);
}
