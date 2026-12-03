/* cerise: NSExtensionItem, one item an app extension receives or
   returns, with its title, text and attachments. */
#import <Foundation/NSObject.h>
#import <Foundation/NSItemProvider.h>
NS_ASSUME_NONNULL_BEGIN
@class NSAttributedString, NSArray, NSDictionary;
API_AVAILABLE(ios(8.0))
@interface NSExtensionItem : NSObject <NSCopying, NSSecureCoding>
@property (nullable, copy, NS_NONATOMIC_IOSONLY) NSAttributedString *attributedTitle;
@property (nullable, copy, NS_NONATOMIC_IOSONLY) NSAttributedString *attributedContentText;
@property (nullable, copy, NS_NONATOMIC_IOSONLY) NSArray<NSItemProvider *> *attachments;
@property (nullable, copy, NS_NONATOMIC_IOSONLY) NSDictionary *userInfo;
@end
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionItemAttributedTitleKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionItemAttributedContentTextKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionItemAttachmentsKey API_AVAILABLE(ios(8.0));
NS_ASSUME_NONNULL_END
