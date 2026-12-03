/* cerise: CPListSection, a section of a CarPlay list. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <CarPlay/CPListItem.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface CPListSection : NSObject <NSSecureCoding>
- (instancetype)initWithItems:(NSArray<id<CPListTemplateItem>> *)items header:(nullable NSString *)header sectionIndexTitle:(nullable NSString *)sectionIndexTitle;
- (instancetype)initWithItems:(NSArray<id<CPListTemplateItem>> *)items;
@property (nonatomic, readonly, copy, nullable) NSString *header;
@property (nonatomic, readonly, copy, nullable) NSString *sectionIndexTitle;
@property (nonatomic, readonly, copy) NSArray<id<CPListTemplateItem>> *items;
- (NSUInteger)indexOfItem:(id<CPListTemplateItem>)item API_AVAILABLE(ios(14.0));
- (nullable id<CPListTemplateItem>)itemAtIndex:(NSUInteger)index API_AVAILABLE(ios(14.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
