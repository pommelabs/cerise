/* cerise: CPListTemplate, a scrolling list of sections and items. */
#import <Foundation/Foundation.h>
#import <CarPlay/CPTemplate.h>
#import <CarPlay/CPListItem.h>
#import <CarPlay/CPListSection.h>
NS_ASSUME_NONNULL_BEGIN
@class CPListTemplate;
API_DEPRECATED("Use the item's handler", ios(12.0, 14.0))
@protocol CPListTemplateDelegate <NSObject>
- (void)listTemplate:(CPListTemplate *)listTemplate didSelectListItem:(CPListItem *)item completionHandler:(void (^)(void))completionHandler;
@end
API_AVAILABLE(ios(12.0))
@interface CPListTemplate : CPTemplate <CPBarButtonProviding>
- (instancetype)initWithTitle:(nullable NSString *)title sections:(NSArray<CPListSection *> *)sections;
@property (nullable, nonatomic, weak) id<CPListTemplateDelegate> delegate API_DEPRECATED("Use the item's handler", ios(12.0, 14.0));
@property (nonatomic, readonly, copy) NSArray<CPListSection *> *sections;
@property (nullable, nonatomic, readonly) NSString *title;
@property (nonatomic, readonly) NSUInteger sectionCount API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) NSUInteger itemCount API_AVAILABLE(ios(14.0));
@property (class, nonatomic, readonly) NSUInteger maximumItemCount API_AVAILABLE(ios(14.0));
@property (class, nonatomic, readonly) NSUInteger maximumSectionCount API_AVAILABLE(ios(14.0));
@property (nonatomic, copy) NSArray<NSString *> *emptyViewTitleVariants API_AVAILABLE(ios(14.0));
@property (nonatomic, copy) NSArray<NSString *> *emptyViewSubtitleVariants API_AVAILABLE(ios(14.0));
@property (nonatomic, strong) NSArray<CPBarButton *> *leadingNavigationBarButtons;
@property (nonatomic, strong) NSArray<CPBarButton *> *trailingNavigationBarButtons;
@property (nonatomic, strong, nullable) CPBarButton *backButton;
- (void)updateSections:(NSArray<CPListSection *> *)sections;
- (nullable NSIndexPath *)indexPathForItem:(id<CPListTemplateItem>)item API_AVAILABLE(ios(14.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
