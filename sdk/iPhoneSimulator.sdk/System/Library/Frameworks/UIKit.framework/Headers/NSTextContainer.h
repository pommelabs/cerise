/* cerise: NSTextContainer. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSParagraphStyle.h>
NS_ASSUME_NONNULL_BEGIN
@class NSLayoutManager, UIBezierPath;
typedef NS_ENUM(NSInteger, NSTextLayoutOrientation) {
    NSTextLayoutOrientationHorizontal = 0,
    NSTextLayoutOrientationVertical = 1,
};
@protocol NSTextLayoutOrientationProvider
@property (readonly, nonatomic) NSTextLayoutOrientation layoutOrientation;
@end
UIKIT_EXTERN
API_AVAILABLE(ios(7.0))
@interface NSTextContainer : NSObject <NSSecureCoding, NSTextLayoutOrientationProvider>
- (instancetype)initWithSize:(CGSize)size NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nullable, assign, nonatomic) NSLayoutManager *layoutManager API_AVAILABLE(ios(9.0));
- (void)replaceLayoutManager:(NSLayoutManager *)newLayoutManager API_AVAILABLE(ios(9.0));
@property (nonatomic) CGSize size;
@property (copy, nonatomic) NSArray<UIBezierPath *> *exclusionPaths;
@property (nonatomic) NSLineBreakMode lineBreakMode;
@property (nonatomic) CGFloat lineFragmentPadding;
@property (nonatomic) NSUInteger maximumNumberOfLines;
- (CGRect)lineFragmentRectForProposedRect:(CGRect)proposedRect atIndex:(NSUInteger)characterIndex writingDirection:(NSWritingDirection)baseWritingDirection remainingRect:(nullable CGRect *)remainingRect;
@property (getter=isSimpleRectangularTextContainer, readonly, nonatomic) BOOL simpleRectangularTextContainer API_AVAILABLE(ios(9.0));
@property (nonatomic) BOOL widthTracksTextView;
@property (nonatomic) BOOL heightTracksTextView;
@end
NS_ASSUME_NONNULL_END
