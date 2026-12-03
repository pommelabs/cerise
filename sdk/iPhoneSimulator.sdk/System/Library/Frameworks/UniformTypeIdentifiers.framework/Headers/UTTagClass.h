/* cerise: tag classes, the kinds of tag (such as filename extensions and
   MIME types) that identify a type. */
#import <UniformTypeIdentifiers/UTDefines.h>
NS_ASSUME_NONNULL_BEGIN
/* The tag class for filename extensions, such as "jpeg". */
UT_EXPORT NSString *const UTTagClassFilenameExtension NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
/* The tag class for MIME types, such as "image/jpeg". */
UT_EXPORT NSString *const UTTagClassMIMEType NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
NS_ASSUME_NONNULL_END
