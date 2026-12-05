/* cerise: UNNotificationAttachment, a file shown with a notification. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface UNNotificationAttachment : NSObject <NSCopying, NSSecureCoding>
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *identifier;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSURL *URL;
@property (NS_NONATOMIC_IOSONLY, readonly, copy) NSString *type;
+ (nullable instancetype)attachmentWithIdentifier:(NSString *)identifier URL:(NSURL *)URL options:(nullable NSDictionary *)options error:(NSError *__autoreleasing *)error;
- (instancetype)init NS_UNAVAILABLE;
@end
FOUNDATION_EXPORT NSString * const UNNotificationAttachmentOptionsTypeHintKey API_AVAILABLE(ios(10.0));
FOUNDATION_EXPORT NSString * const UNNotificationAttachmentOptionsThumbnailHiddenKey API_AVAILABLE(ios(10.0));
FOUNDATION_EXPORT NSString * const UNNotificationAttachmentOptionsThumbnailClippingRectKey API_AVAILABLE(ios(10.0));
FOUNDATION_EXPORT NSString * const UNNotificationAttachmentOptionsThumbnailTimeKey API_AVAILABLE(ios(10.0));
NS_ASSUME_NONNULL_END
