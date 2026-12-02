/* cerise: UIWindowSceneGeometryPreferences. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIApplication.h>
#import <UIKit/UIWindowScene.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(16.0)) NS_SWIFT_UI_ACTOR
@interface UIWindowSceneGeometryPreferences : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN API_AVAILABLE(ios(16.0)) NS_SWIFT_UI_ACTOR
@interface UIWindowSceneGeometryPreferencesIOS : UIWindowSceneGeometryPreferences
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithInterfaceOrientations:(UIInterfaceOrientationMask)interfaceOrientations NS_DESIGNATED_INITIALIZER;
@property (nonatomic, assign) UIInterfaceOrientationMask interfaceOrientations;
@end
@interface UIWindowScene (UIWindowSceneGeometryPreferences)
- (void)requestGeometryUpdateWithPreferences:(UIWindowSceneGeometryPreferences *)geometryPreferences errorHandler:(void (^ _Nullable)(NSError *error))errorHandler API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
