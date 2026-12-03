/* cerise: UIApplicationShortcutItem, Home Screen quick actions. Written
   from Apple's UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN

typedef NS_ENUM(NSInteger, UIApplicationShortcutIconType) {
  UIApplicationShortcutIconTypeCompose,
  UIApplicationShortcutIconTypePlay,
  UIApplicationShortcutIconTypePause,
  UIApplicationShortcutIconTypeAdd,
  UIApplicationShortcutIconTypeLocation,
  UIApplicationShortcutIconTypeSearch,
  UIApplicationShortcutIconTypeShare,
} API_AVAILABLE(ios(9.0));

API_AVAILABLE(ios(9.0))
@interface UIApplicationShortcutIcon : NSObject <NSCopying>
+ (instancetype)iconWithType:(UIApplicationShortcutIconType)type;
+ (instancetype)iconWithTemplateImageName:(NSString *)templateImageName;
+ (instancetype)iconWithSystemImageName:(NSString *)systemImageName API_AVAILABLE(ios(13.0));
@end

API_AVAILABLE(ios(9.0))
@interface UIApplicationShortcutItem : NSObject <NSCopying, NSMutableCopying>
- (instancetype)initWithType:(NSString *)type localizedTitle:(NSString *)localizedTitle localizedSubtitle:(nullable NSString *)localizedSubtitle icon:(nullable UIApplicationShortcutIcon *)icon userInfo:(nullable NSDictionary<NSString *, id <NSSecureCoding>> *)userInfo NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithType:(NSString *)type localizedTitle:(NSString *)localizedTitle;
@property (nonatomic, copy, readonly) NSString *type;
@property (nonatomic, copy, readonly) NSString *localizedTitle;
@property (nullable, nonatomic, copy, readonly) NSString *localizedSubtitle;
@property (nullable, nonatomic, copy, readonly) UIApplicationShortcutIcon *icon;
@property (nullable, nonatomic, copy, readonly) NSDictionary<NSString *, id <NSSecureCoding>> *userInfo;
@property (nullable, nonatomic, copy, readonly) id targetContentIdentifier API_AVAILABLE(ios(13.0));
@end

API_AVAILABLE(ios(9.0))
@interface UIMutableApplicationShortcutItem : UIApplicationShortcutItem
@property (nonatomic, copy) NSString *type;
@property (nonatomic, copy) NSString *localizedTitle;
@property (nullable, nonatomic, copy) NSString *localizedSubtitle;
@property (nullable, nonatomic, copy) UIApplicationShortcutIcon *icon;
@property (nullable, nonatomic, copy) NSDictionary<NSString *, id <NSSecureCoding>> *userInfo;
@property (nullable, nonatomic, copy) id targetContentIdentifier API_AVAILABLE(ios(13.0));
@end

NS_ASSUME_NONNULL_END
