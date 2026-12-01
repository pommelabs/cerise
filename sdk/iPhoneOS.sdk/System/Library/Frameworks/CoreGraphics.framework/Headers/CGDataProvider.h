/* cerise: CGDataProvider. */
#ifndef __CERISE_CGDATAPROVIDER__
#define __CERISE_CGDATAPROVIDER__
#include <CoreGraphics/CGBase.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGDataProvider *CGDataProviderRef;
typedef void (*CGDataProviderReleaseDataCallback)(void * _Nullable info, const void *data, size_t size);
CG_EXTERN CFTypeID CGDataProviderGetTypeID(void);
CG_EXTERN CGDataProviderRef _Nullable CGDataProviderCreateWithData(void * _Nullable info, const void * _Nullable data, size_t size, CGDataProviderReleaseDataCallback _Nullable releaseData);
CG_EXTERN CGDataProviderRef _Nullable CGDataProviderCreateWithCFData(CFDataRef _Nullable data);
CG_EXTERN CGDataProviderRef _Nullable CGDataProviderCreateWithURL(CFURLRef _Nullable url);
CG_EXTERN CGDataProviderRef _Nullable CGDataProviderCreateWithFilename(const char * _Nullable filename);
CG_EXTERN CGDataProviderRef _Nullable CGDataProviderRetain(CGDataProviderRef _Nullable provider);
CG_EXTERN void CGDataProviderRelease(CGDataProviderRef _Nullable provider);
CG_EXTERN CFDataRef _Nullable CGDataProviderCopyData(CGDataProviderRef _Nullable provider);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
