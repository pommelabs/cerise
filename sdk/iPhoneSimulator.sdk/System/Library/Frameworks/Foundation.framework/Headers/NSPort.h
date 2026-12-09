/* cerise: NSPort's declarations, for code that names them: its delegate
   protocol is among the protocols Dart's objective_c package binds. */
#import <Foundation/NSObject.h>
NS_ASSUME_NONNULL_BEGIN
/* A native socket handle: a file descriptor on iOS. */
typedef int NSSocketNativeHandle;
@class NSPort, NSPortMessage, NSRunLoop;
@protocol NSPortDelegate <NSObject>
@optional
- (void)handlePortMessage:(NSPortMessage *)message;
@end
@interface NSPort : NSObject <NSCopying, NSCoding>
@end
NS_ASSUME_NONNULL_END
