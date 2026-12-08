/* cerise: CVBuffer, the base type of CoreVideo's buffers. */
#ifndef CVBUFFER_H
#define CVBUFFER_H
#include <CoreVideo/CVBase.h>
#include <CoreVideo/CVReturn.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
typedef struct CV_BRIDGED_TYPE(id) __CVBuffer *CVBufferRef;
CV_EXPORT CVBufferRef _Nullable CVBufferRetain(CVBufferRef _Nullable buffer) API_AVAILABLE(ios(4.0));
CV_EXPORT void CVBufferRelease(CV_RELEASES_ARGUMENT CVBufferRef _Nullable buffer) API_AVAILABLE(ios(4.0));
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
