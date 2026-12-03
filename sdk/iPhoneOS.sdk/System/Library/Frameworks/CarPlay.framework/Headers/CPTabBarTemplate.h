/* cerise: CPTabBarTemplate, the root template that shows other templates
   as tabs. */
#import <Foundation/Foundation.h>
#import <CarPlay/CPTemplate.h>
NS_ASSUME_NONNULL_BEGIN
@class CPTabBarTemplate;
API_AVAILABLE(ios(14.0))
@protocol CPTabBarTemplateDelegate <NSObject>
- (void)tabBarTemplate:(CPTabBarTemplate *)tabBarTemplate didSelectTemplate:(__kindof CPTemplate *)selectedTemplate;
@end
API_AVAILABLE(ios(14.0))
@interface CPTabBarTemplate : CPTemplate
- (instancetype)initWithTemplates:(NSArray<__kindof CPTemplate *> *)templates NS_DESIGNATED_INITIALIZER;
@property (nonatomic, weak, nullable) id<CPTabBarTemplateDelegate> delegate;
@property (class, nonatomic, readonly) NSUInteger maximumTabCount;
@property (nonatomic, readonly) NSArray<__kindof CPTemplate *> *templates;
@property (nonatomic, readonly, nullable) __kindof CPTemplate *selectedTemplate;
- (void)updateTemplates:(NSArray<__kindof CPTemplate *> *)newTemplates;
- (void)selectTemplate:(__kindof CPTemplate *)newTemplate API_AVAILABLE(ios(17.0));
- (void)selectTemplateAtIndex:(NSInteger)index API_AVAILABLE(ios(17.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
