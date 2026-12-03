/* cerise: CPGridTemplate, a grid of up to eight buttons. */
#import <Foundation/Foundation.h>
#import <CarPlay/CPTemplate.h>
#import <CarPlay/CPGridButton.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface CPGridTemplate : CPTemplate <CPBarButtonProviding>
- (instancetype)initWithTitle:(nullable NSString *)title gridButtons:(NSArray<CPGridButton *> *)gridButtons;
@property (nonatomic, readonly) NSArray<CPGridButton *> *gridButtons;
@property (nonatomic, readonly) NSString *title;
@property (nonatomic, strong) NSArray<CPBarButton *> *leadingNavigationBarButtons;
@property (nonatomic, strong) NSArray<CPBarButton *> *trailingNavigationBarButtons;
@property (nonatomic, strong, nullable) CPBarButton *backButton;
- (void)updateGridButtons:(NSArray<CPGridButton *> *)gridButtons API_AVAILABLE(ios(15.0));
- (void)updateTitle:(NSString *)title API_AVAILABLE(ios(15.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
