/* cerise: WCSessionFile and WCSessionFileTransfer, files sent between the
   phone and the watch. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(9.0))
@interface WCSessionFile : NSObject
@property (nonatomic, readonly) NSURL *fileURL;
@property (nonatomic, copy, readonly, nullable) NSDictionary<NSString *, id> *metadata;
@end
API_AVAILABLE(ios(9.0))
@interface WCSessionFileTransfer : NSObject
@property (nonatomic, readonly) WCSessionFile *file;
@property (nonatomic, readonly) NSProgress *progress API_AVAILABLE(ios(12.0));
@property (nonatomic, readonly, getter=isTransferring) BOOL transferring;
- (void)cancel;
@end
NS_ASSUME_NONNULL_END
