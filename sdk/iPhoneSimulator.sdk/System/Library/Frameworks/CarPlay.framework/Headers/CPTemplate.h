/* cerise: CPTemplate, the base class of CarPlay's templates. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
@class CPBarButton;
API_AVAILABLE(ios(12.0))
@interface CPTemplate : NSObject <NSSecureCoding>
@property (nullable, nonatomic, strong) id userInfo;
@property (nonatomic, strong, nullable) UITabBarItem *tabBarItem API_AVAILABLE(ios(14.0));
@property (nonatomic, copy, nullable) NSString *tabTitle API_AVAILABLE(ios(14.0));
@property (nonatomic, strong, nullable) UIImage *tabImage API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) UITabBarSystemItem tabSystemItem API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) BOOL showsTabBadge API_AVAILABLE(ios(14.0));
@end
@protocol CPBarButtonProviding <NSObject>
@property (nonatomic, strong) NSArray<CPBarButton *> *leadingNavigationBarButtons;
@property (nonatomic, strong) NSArray<CPBarButton *> *trailingNavigationBarButtons;
@property (nonatomic, strong, nullable) CPBarButton *backButton;
@end
API_AVAILABLE(ios(12.0))
@interface CPBarButton : NSObject <NSSecureCoding>
- (instancetype)initWithTitle:(NSString *)title handler:(void (^_Nullable)(CPBarButton *barButton))handler API_AVAILABLE(ios(14.0));
- (instancetype)initWithImage:(UIImage *)image handler:(void (^_Nullable)(CPBarButton *barButton))handler API_AVAILABLE(ios(14.0));
@property (nonatomic, assign, getter=isEnabled) BOOL enabled;
@property (nullable, nonatomic, copy) NSString *title;
@property (nullable, nonatomic, strong) UIImage *image;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
