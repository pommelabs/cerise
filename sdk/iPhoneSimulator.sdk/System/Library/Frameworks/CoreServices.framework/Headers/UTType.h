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

Boolean UTTypeEqual(CFStringRef inUTI1, CFStringRef inUTI2);
Boolean UTTypeConformsTo(CFStringRef inUTI, CFStringRef inConformsToUTI);
Boolean UTTypeIsDeclared(CFStringRef inUTI) API_AVAILABLE(ios(8.0));
Boolean UTTypeIsDynamic(CFStringRef inUTI) API_AVAILABLE(ios(8.0));

CF_IMPLICIT_BRIDGING_DISABLED

/* The Create and Copy functions are outside the implicit bridging region and
   carry no ownership attribute, so Swift imports their results as
   Unmanaged<...>? and callers take the retained value, as Apple's API diffs
   for MobileCoreServices list them. */
CFStringRef _Nullable UTTypeCreatePreferredIdentifierForTag(CFStringRef inTagClass, CFStringRef inTag, CFStringRef _Nullable inConformingToUTI);
CFArrayRef _Nullable UTTypeCreateAllIdentifiersForTag(CFStringRef inTagClass, CFStringRef inTag, CFStringRef _Nullable inConformingToUTI);
CFStringRef _Nullable UTTypeCopyPreferredTagWithClass(CFStringRef inUTI, CFStringRef inTagClass);
CFArrayRef _Nullable UTTypeCopyAllTagsWithClass(CFStringRef inUTI, CFStringRef inTagClass) API_AVAILABLE(ios(8.0));
CFStringRef _Nullable UTTypeCopyDescription(CFStringRef inUTI);

__END_DECLS
CF_ASSUME_NONNULL_END
#endif
