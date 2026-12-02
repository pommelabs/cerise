/* cerise: CVReturn. */
#ifndef CVRETURN_H
#define CVRETURN_H
#include <CoreVideo/CVBase.h>
typedef int32_t CVReturn;
enum {
  kCVReturnSuccess = 0,
  kCVReturnFirst = -6660,
  kCVReturnError = kCVReturnFirst,
  kCVReturnInvalidArgument = -6661,
  kCVReturnAllocationFailed = -6662,
  kCVReturnUnsupported = -6663,
  kCVReturnInvalidPixelFormat = -6680,
  kCVReturnInvalidSize = -6681,
  kCVReturnPixelBufferNotOpenGLCompatible = -6683,
  kCVReturnPixelBufferNotMetalCompatible = -6684,
  kCVReturnLast = -6699
};
#endif
