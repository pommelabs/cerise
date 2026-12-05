/* cerise: SSReadingList, Safari's Reading List. Written from Apple's
   public documentation (developer.apple.com/documentation/safariservices/
   ssreadinglist). */
#import <Foundation/Foundation.h>
#import <SafariServices/SFFoundation.h>
NS_ASSUME_NONNULL_BEGIN
SF_EXTERN NSString * const SSReadingListErrorDomain API_AVAILABLE(ios(7.0));
typedef NS_ENUM(NSInteger, SSReadingListErrorCode) {
    SSReadingListErrorURLSchemeNotAllowed = 1,
} API_AVAILABLE(ios(7.0));
API_AVAILABLE(ios(7.0))
@interface SSReadingList : NSObject
+ (nullable SSReadingList *)defaultReadingList;
+ (BOOL)supportsURL:(NSURL *)URL;
- (BOOL)addReadingListItemWithURL:(NSURL *)URL title:(nullable NSString *)title previewText:(nullable NSString *)previewText error:(NSError **)error;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
