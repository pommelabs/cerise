/* cerise: WKBackForwardList, a web view's history. */
#import <WebKit/WKBackForwardListItem.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKBackForwardList : NSObject
@property (nullable, nonatomic, readonly, strong) WKBackForwardListItem *currentItem;
@property (nullable, nonatomic, readonly, strong) WKBackForwardListItem *backItem;
@property (nullable, nonatomic, readonly, strong) WKBackForwardListItem *forwardItem;
- (nullable WKBackForwardListItem *)itemAtIndex:(NSInteger)index;
@property (nonatomic, readonly, copy) NSArray<WKBackForwardListItem *> *backList;
@property (nonatomic, readonly, copy) NSArray<WKBackForwardListItem *> *forwardList;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
