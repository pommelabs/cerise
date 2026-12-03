/* cerise: UTType.h, converting between Uniform Type Identifiers and tags
   such as filename extensions and MIME types. */
#ifndef CERISE_CORESERVICES_UTTYPE_H
#define CERISE_CORESERVICES_UTTYPE_H
#include <CoreFoundation/CoreFoundation.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED
__BEGIN_DECLS

extern const CFStringRef kUTExportedTypeDeclarationsKey;
extern const CFStringRef kUTImportedTypeDeclarationsKey;
extern const CFStringRef kUTTypeIdentifierKey;
extern const CFStringRef kUTTypeTagSpecificationKey;
extern const CFStringRef kUTTypeConformsToKey;
extern const CFStringRef kUTTypeDescriptionKey;
extern const CFStringRef kUTTagClassFilenameExtension;
extern const CFStringRef kUTTagClassMIMEType;

CFStringRef _Nullable UTTypeCreatePreferredIdentifierForTag(CFStringRef inTagClass, CFStringRef inTag, CFStringRef _Nullable inConformingToUTI) CF_RETURNS_RETAINED;
CFArrayRef _Nullable UTTypeCreateAllIdentifiersForTag(CFStringRef inTagClass, CFStringRef inTag, CFStringRef _Nullable inConformingToUTI) CF_RETURNS_RETAINED;
CFStringRef _Nullable UTTypeCopyPreferredTagWithClass(CFStringRef inUTI, CFStringRef inTagClass) CF_RETURNS_RETAINED;
CFArrayRef _Nullable UTTypeCopyAllTagsWithClass(CFStringRef inUTI, CFStringRef inTagClass) CF_RETURNS_RETAINED;
Boolean UTTypeEqual(CFStringRef inUTI1, CFStringRef inUTI2);
Boolean UTTypeConformsTo(CFStringRef inUTI, CFStringRef inConformsToUTI);
CFStringRef _Nullable UTTypeCopyDescription(CFStringRef inUTI) CF_RETURNS_RETAINED;
Boolean UTTypeIsDeclared(CFStringRef inUTI);
Boolean UTTypeIsDynamic(CFStringRef inUTI);

__END_DECLS
CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
