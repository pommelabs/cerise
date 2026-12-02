/* cerise: UIToolTipInteraction. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIInteraction.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UIToolTipInteractionDelegate;
@class UIToolTipConfiguration;
UIKIT_EXTERN API_AVAILABLE(ios(15.0)) NS_SWIFT_UI_ACTOR
@interface UIToolTipConfiguration : NSObject
@property (nonatomic, readonly, copy) NSString *toolTip;
@property (nonatomic, readonly) CGRect sourceRect;
+ (instancetype)configurationWithToolTip:(NSString *)toolTip;
+ (instancetype)configurationWithToolTip:(NSString *)toolTip inRect:(CGRect)sourceRect;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN API_AVAILABLE(ios(15.0)) NS_SWIFT_UI_ACTOR
@interface UIToolTipInteraction : NSObject <UIInteraction>
@property (nonatomic, weak, nullable) id<UIToolTipInteractionDelegate> delegate;
@property (nonatomic, getter=isEnabled) BOOL enabled;
@property (nonatomic, copy, nullable) NSString *defaultToolTip;
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithDefaultToolTip:(NSString *)defaultToolTip;
@end
API_AVAILABLE(ios(15.0)) NS_SWIFT_UI_ACTOR
@protocol UIToolTipInteractionDelegate <NSObject>
@optional
- (nullable UIToolTipConfiguration *)toolTipInteraction:(UIToolTipInteraction *)interaction configurationAtPoint:(CGPoint)point;
@end
NS_ASSUME_NONNULL_END
