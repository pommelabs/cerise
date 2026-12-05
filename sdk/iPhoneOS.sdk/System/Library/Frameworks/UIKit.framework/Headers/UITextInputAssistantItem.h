/* cerise: UITextInputAssistantItem, the shortcut bar above the iPad
   keyboard. Written from Apple's public UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIBarButtonItem.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(9.0)) NS_SWIFT_UI_ACTOR
@interface UITextInputAssistantItem : NSObject
@property (nonatomic) BOOL allowsHidingShortcuts;
@property (nonatomic, copy) NSArray<UIBarButtonItemGroup *> *leadingBarButtonGroups;
@property (nonatomic, copy) NSArray<UIBarButtonItemGroup *> *trailingBarButtonGroups;
@end
NS_ASSUME_NONNULL_END
