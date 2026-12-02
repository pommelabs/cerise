/* cerise: trait definitions (iOS 17). A subset: the system traits are
   classes that conform to UITraitDefinition, used to register for trait
   changes. Written from Apple's UITraitDefinition documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UITraitDefinition <NSObject>
@property (class, nonatomic, readonly, copy) NSString *identifier;
@property (class, nonatomic, readonly, copy) NSString *name;
@property (class, nonatomic, readonly) BOOL affectsColorAppearance;
@end
typedef Class<UITraitDefinition> UITrait;
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitUserInterfaceIdiom : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitUserInterfaceStyle : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitDisplayScale : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitHorizontalSizeClass : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitVerticalSizeClass : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitPreferredContentSizeCategory : NSObject <UITraitDefinition>
@end
UIKIT_EXTERN API_AVAILABLE(ios(17.0))
@interface UITraitLayoutDirection : NSObject <UITraitDefinition>
@end
NS_ASSUME_NONNULL_END
