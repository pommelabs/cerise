/* cerise: CVImageBuffer. */
#ifndef CVIMAGEBUFFER_H
#define CVIMAGEBUFFER_H
#include <CoreVideo/CVBuffer.h>
#include <CoreGraphics/CoreGraphics.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
typedef CVBufferRef CVImageBufferRef;
CV_EXPORT CGSize CVImageBufferGetEncodedSize(CVImageBufferRef imageBuffer);
CV_EXPORT CGSize CVImageBufferGetDisplaySize(CVImageBufferRef imageBuffer);
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
