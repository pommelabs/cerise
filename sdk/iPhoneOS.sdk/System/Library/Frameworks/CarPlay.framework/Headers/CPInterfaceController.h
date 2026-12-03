/* cerise: CPInterfaceController, which manages the stack of templates on
   the CarPlay screen. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <CarPlay/CPTemplate.h>
NS_ASSUME_NONNULL_BEGIN
@protocol CPInterfaceControllerDelegate;
API_AVAILABLE(ios(12.0))
@interface CPInterfaceController : NSObject
@property (nonatomic, weak, nullable) id<CPInterfaceControllerDelegate> delegate;
@property (nonatomic, assign) BOOL prefersDarkUserInterfaceStyle API_AVAILABLE(ios(13.0));
- (void)setRootTemplate:(CPTemplate *)rootTemplate animated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)setRootTemplate:(CPTemplate *)rootTemplate animated:(BOOL)animated API_DEPRECATED_WITH_REPLACEMENT("-setRootTemplate:animated:completion:", ios(12.0, 14.0));
- (void)pushTemplate:(CPTemplate *)templateToPush animated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)pushTemplate:(CPTemplate *)templateToPush animated:(BOOL)animated API_DEPRECATED_WITH_REPLACEMENT("-pushTemplate:animated:completion:", ios(12.0, 14.0));
- (void)popTemplateAnimated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)popTemplateAnimated:(BOOL)animated API_DEPRECATED_WITH_REPLACEMENT("-popTemplateAnimated:completion:", ios(12.0, 14.0));
- (void)popToRootTemplateAnimated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)popToRootTemplateAnimated:(BOOL)animated API_DEPRECATED_WITH_REPLACEMENT("-popToRootTemplateAnimated:completion:", ios(12.0, 14.0));
- (void)popToTemplate:(CPTemplate *)targetTemplate animated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)presentTemplate:(CPTemplate *)templateToPresent animated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
- (void)dismissTemplateAnimated:(BOOL)animated completion:(void (^_Nullable)(BOOL success, NSError *_Nullable error))completion API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable) __kindof CPTemplate *presentedTemplate;
@property (nonatomic, readonly) __kindof CPTemplate *rootTemplate;
@property (nonatomic, readonly, nullable) __kindof CPTemplate *topTemplate;
@property (nonatomic, readonly) NSArray<__kindof CPTemplate *> *templates;
@property (nonatomic, readonly) UITraitCollection *carTraitCollection API_AVAILABLE(ios(14.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(12.0))
@protocol CPInterfaceControllerDelegate <NSObject>
@optional
- (void)templateWillAppear:(CPTemplate *)aTemplate animated:(BOOL)animated;
- (void)templateDidAppear:(CPTemplate *)aTemplate animated:(BOOL)animated;
- (void)templateWillDisappear:(CPTemplate *)aTemplate animated:(BOOL)animated;
- (void)templateDidDisappear:(CPTemplate *)aTemplate animated:(BOOL)animated;
@end
NS_ASSUME_NONNULL_END
