/* cerise: CPListItem and the CPListTemplateItem and CPSelectableListItem
   protocols, the rows of a CarPlay list. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, CPListItemAccessoryType) {
    CPListItemAccessoryTypeNone = 0,
    CPListItemAccessoryTypeDisclosureIndicator,
    CPListItemAccessoryTypeCloud,
} API_AVAILABLE(ios(14.0));
typedef NS_ENUM(NSInteger, CPListItemPlayingIndicatorLocation) {
    CPListItemPlayingIndicatorLocationLeading = 0,
    CPListItemPlayingIndicatorLocationTrailing,
} API_AVAILABLE(ios(14.0));
API_AVAILABLE(ios(14.0))
@protocol CPListTemplateItem <NSObject>
@property (nullable, nonatomic, readonly, copy) NSString *text;
@property (nullable, nonatomic, strong) id userInfo;
@property (nonatomic, assign, getter=isEnabled) BOOL enabled API_AVAILABLE(ios(15.0));
@end
API_AVAILABLE(ios(14.0))
@protocol CPSelectableListItem <CPListTemplateItem>
@property (nullable, nonatomic, copy) void (^handler)(id<CPSelectableListItem> item, dispatch_block_t completionBlock);
@end
API_AVAILABLE(ios(12.0))
@interface CPListItem : NSObject <CPSelectableListItem, NSSecureCoding>
- (instancetype)initWithText:(nullable NSString *)text detailText:(nullable NSString *)detailText image:(nullable UIImage *)image accessoryImage:(nullable UIImage *)accessoryImage accessoryType:(CPListItemAccessoryType)accessoryType API_AVAILABLE(ios(14.0));
- (instancetype)initWithText:(nullable NSString *)text detailText:(nullable NSString *)detailText image:(nullable UIImage *)image;
- (instancetype)initWithText:(nullable NSString *)text detailText:(nullable NSString *)detailText;
@property (nullable, nonatomic, readonly, copy) NSString *text;
@property (nullable, nonatomic, readonly, copy) NSString *detailText;
@property (nullable, nonatomic, readonly, strong) UIImage *image;
@property (nullable, nonatomic, readonly, strong) UIImage *accessoryImage API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) CPListItemAccessoryType accessoryType API_AVAILABLE(ios(14.0));
@property (nonatomic, assign, getter=isExplicitContent) BOOL explicitContent API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) CGFloat playbackProgress API_AVAILABLE(ios(14.0));
@property (nonatomic, assign, getter=isPlaying) BOOL playing API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) CPListItemPlayingIndicatorLocation playingIndicatorLocation API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) BOOL showsExplicitLabel API_DEPRECATED_WITH_REPLACEMENT("explicitContent", ios(12.0, 14.0)) API_AVAILABLE(ios(14.0));
@property (nonatomic, assign) BOOL showsDisclosureIndicator API_DEPRECATED_WITH_REPLACEMENT("accessoryType", ios(12.0, 14.0));
@property (nullable, nonatomic, strong) id userInfo;
@property (nullable, nonatomic, copy) void (^handler)(id<CPSelectableListItem> item, dispatch_block_t completionBlock) API_AVAILABLE(ios(14.0));
@property (nonatomic, assign, getter=isEnabled) BOOL enabled API_AVAILABLE(ios(15.0));
- (void)setText:(NSString *)text API_AVAILABLE(ios(14.0));
- (void)setDetailText:(nullable NSString *)detailText API_AVAILABLE(ios(14.0));
- (void)setImage:(nullable UIImage *)image API_AVAILABLE(ios(14.0));
- (void)setAccessoryImage:(nullable UIImage *)accessoryImage API_AVAILABLE(ios(14.0));
@property (class, nonatomic, readonly) CGSize maximumImageSize API_AVAILABLE(ios(14.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
