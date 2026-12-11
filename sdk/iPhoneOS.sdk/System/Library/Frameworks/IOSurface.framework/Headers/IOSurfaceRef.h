/* cerise: IOSurfaceRef, shared image buffers. A subset: creating a surface
 * from a property dictionary, its property keys, and reading its geometry.
 *
 * Written from Apple's public IOSurface documentation
 * (developer.apple.com/documentation/iosurface).
 */
#ifndef __CERISE_IOSURFACEREF__
#define __CERISE_IOSURFACEREF__
#include <CoreFoundation/CoreFoundation.h>
#include <sys/cdefs.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
typedef struct CF_BRIDGED_TYPE(id) __IOSurface *IOSurfaceRef;
typedef uint32_t IOSurfaceID;
extern const CFStringRef kIOSurfaceAllocSize API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceWidth API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceHeight API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceBytesPerRow API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceBytesPerElement API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceElementWidth API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceElementHeight API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceOffset API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneInfo API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneWidth API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneHeight API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneBytesPerRow API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneOffset API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneSize API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneBase API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneBytesPerElement API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneElementWidth API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePlaneElementHeight API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceCacheMode API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfaceIsGlobal API_AVAILABLE(ios(11.0));
extern const CFStringRef kIOSurfacePixelFormat API_AVAILABLE(ios(11.0));
CFTypeID IOSurfaceGetTypeID(void) API_AVAILABLE(ios(11.0));
IOSurfaceRef _Nullable IOSurfaceCreate(CFDictionaryRef properties) CF_RETURNS_RETAINED API_AVAILABLE(ios(11.0));
IOSurfaceID IOSurfaceGetID(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
IOSurfaceRef _Nullable IOSurfaceLookup(IOSurfaceID csid) CF_RETURNS_RETAINED API_AVAILABLE(ios(11.0));
void *IOSurfaceGetBaseAddress(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetAllocSize(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetWidth(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetHeight(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetBytesPerElement(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetBytesPerRow(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetElementWidth(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetElementHeight(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
OSType IOSurfaceGetPixelFormat(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetPlaneCount(IOSurfaceRef buffer) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetWidthOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetHeightOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetBytesPerElementOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetBytesPerRowOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetElementWidthOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
size_t IOSurfaceGetElementHeightOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
void *IOSurfaceGetBaseAddressOfPlane(IOSurfaceRef buffer, size_t planeIndex) API_AVAILABLE(ios(11.0));
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
