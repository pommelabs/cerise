// cerise: static inline helpers the os overlay's bodies call, for values
// the C headers define as macros. After the Swift project's
// stdlib/public/SwiftShims/OSOverlayShims.h (swift-5.2.5-RELEASE),
// Copyright (c) 2014 - 2017 Apple Inc. and the Swift project authors,
// Apache License v2.0 with Runtime Library Exception.
#ifndef CERISE_OS_OVERLAY_SHIMS_H
#define CERISE_OS_OVERLAY_SHIMS_H
#include <os/log.h>
#include <os/signpost.h>

static inline os_log_t _Nonnull _swift_os_log_default(void) {
  return OS_LOG_DEFAULT;
}

static inline os_log_t _Nonnull _swift_os_log_disabled(void) {
  return OS_LOG_DISABLED;
}

static inline const char * _Nonnull _swift_os_signpost_points_of_interest(void) {
  return OS_LOG_CATEGORY_POINTS_OF_INTEREST;
}

static inline os_signpost_id_t _swift_os_signpost_id_exclusive(void) {
  return OS_SIGNPOST_ID_EXCLUSIVE;
}

static inline os_signpost_id_t _swift_os_signpost_id_invalid(void) {
  return OS_SIGNPOST_ID_INVALID;
}

static inline os_signpost_id_t _swift_os_signpost_id_null(void) {
  return OS_SIGNPOST_ID_NULL;
}
#endif
