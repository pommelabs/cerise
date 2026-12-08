/* cerise: NSTextAttachment. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, NSTextContainer, NSLayoutManager;
@protocol NSTextAttachmentContainer <NSObject>
- (nullable UIImage *)imageForBounds:(CGRect)imageBounds textContainer:(nullable NSTextContainer *)textContainer characterIndex:(NSUInteger)charIndex;
- (CGRect)attachmentBoundsForTextContainer:(nullable NSTextContainer *)textContainer proposedLineFragment:(CGRect)lineFrag glyphPosition:(CGPoint)position characterIndex:(NSUInteger)charIndex;
@end
UIKIT_EXTERN
API_AVAILABLE(ios(7.0))
@interface NSTextAttachment : NSObject <NSTextAttachmentContainer, NSSecureCoding>
- (instancetype)initWithData:(nullable NSData *)contentData ofType:(nullable NSString *)uti NS_DESIGNATED_INITIALIZER;
@property (nullable, copy, nonatomic) NSData *contents;
@property (nullable, copy, nonatomic) NSString *fileType;
@property (nullable, strong, nonatomic) UIImage *image;
@property (nonatomic) CGRect bounds;
+ (NSTextAttachment *)textAttachmentWithImage:(UIImage *)image API_AVAILABLE(ios(13.0));
@end
@interface NSAttributedString (NSAttributedStringAttachmentConveniences)
+ (instancetype)attributedStringWithAttachment:(NSTextAttachment *)attachment API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
