/* cerise: GCColor, the colour of a controller's light. */
#import <GameController/GCExtern.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.0))
@interface GCColor : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithRed:(float)red green:(float)green blue:(float)blue;
@property (nonatomic, readonly) float red;
@property (nonatomic, readonly) float green;
@property (nonatomic, readonly) float blue;
@end
NS_ASSUME_NONNULL_END
