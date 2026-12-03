/* cerise: QLPreviewItem, an item a preview controller can show. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

@protocol QLPreviewItem <NSObject>
@property (readonly, nullable, nonatomic) NSURL *previewItemURL;
@optional
@property (readonly, nullable, nonatomic) NSString *previewItemTitle;
@end

@interface NSURL (QLPreviewConvenienceAdditions) <QLPreviewItem>
@end

NS_ASSUME_NONNULL_END
