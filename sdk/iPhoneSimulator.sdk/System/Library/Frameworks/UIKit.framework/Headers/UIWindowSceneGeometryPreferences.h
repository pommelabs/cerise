/* cerise: window scene geometry preferences (iOS 16), passed to
   -[UIWindowScene requestGeometryUpdateWithPreferences:errorHandler:].
   Written from Apple's UIWindowSceneGeometryPreferences documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIApplication.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(16.0))
@interface UIWindowSceneGeometryPreferences : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN API_AVAILABLE(ios(16.0))
@interface UIWindowSceneGeometryPreferencesIOS : UIWindowSceneGeometryPreferences
- (instancetype)init;
- (instancetype)initWithInterfaceOrientations:(UIInterfaceOrientationMask)interfaceOrientations;
@property (nonatomic, assign) UIInterfaceOrientationMask interfaceOrientations;
@end
NS_ASSUME_NONNULL_END
