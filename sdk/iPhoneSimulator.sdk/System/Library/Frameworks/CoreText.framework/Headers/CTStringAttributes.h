/* cerise: the attribute keys Core Text reads from an attributed string.
   A subset. */
#ifndef __CERISE_CTSTRINGATTRIBUTES__
#define __CERISE_CTSTRINGATTRIBUTES__
#include <CoreText/CTDefines.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CT_EXPORT const CFStringRef kCTFontAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTKernAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTLigatureAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTForegroundColorAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTForegroundColorFromContextAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTStrokeWidthAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTStrokeColorAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTUnderlineStyleAttributeName API_AVAILABLE(ios(3.2));
CT_EXPORT const CFStringRef kCTBaselineOffsetAttributeName API_AVAILABLE(ios(11.0));
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
