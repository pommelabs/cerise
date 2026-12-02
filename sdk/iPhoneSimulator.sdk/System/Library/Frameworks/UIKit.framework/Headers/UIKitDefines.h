/* cerise: UIKitDefines. */
#import <Foundation/Foundation.h>
#import <Availability.h>
#import <TargetConditionals.h>
#ifdef __cplusplus
#define UIKIT_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define UIKIT_EXTERN extern __attribute__((visibility("default")))
#endif
#define UIKIT_STATIC_INLINE static inline
#define UIKIT_EXTERN_CLASS __attribute__((visibility("default")))
#define UIKIT_CLASS_AVAILABLE_IOS_ONLY(v)
#define UIKIT_FINAL __attribute__((objc_subclassing_restricted))
#define UIKIT_AVAILABLE_TVOS_ONLY(v)
#define UIKIT_SWIFT_FORWARD_DECLARE(_type)
#define UI_APPEARANCE_SELECTOR __attribute__((annotate("ui_appearance_selector")))
#define UIKIT_HEADER_AUDIT_BEGIN NS_HEADER_AUDIT_BEGIN
#define UIKIT_HEADER_AUDIT_END NS_HEADER_AUDIT_END
#define UI_APP_EXTENSION_API_ONLY
