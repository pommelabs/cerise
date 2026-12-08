/* cerise: NSParagraphStyle. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSText.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, NSLineBreakMode) {
    NSLineBreakByWordWrapping = 0,
    NSLineBreakByCharWrapping = 1,
    NSLineBreakByClipping = 2,
    NSLineBreakByTruncatingHead = 3,
    NSLineBreakByTruncatingTail = 4,
    NSLineBreakByTruncatingMiddle = 5,
};
typedef NS_OPTIONS(NSUInteger, NSLineBreakStrategy) {
    NSLineBreakStrategyNone = 0,
    NSLineBreakStrategyPushOut = 1,
    NSLineBreakStrategyHangulWordPriority = 2,
    NSLineBreakStrategyStandard = 65535,
};
typedef NSString *NSTextTabOptionKey NS_TYPED_ENUM;
UIKIT_EXTERN NSTextTabOptionKey const NSTabColumnTerminatorsAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NS_SWIFT_SENDABLE
API_AVAILABLE(ios(7.0))
@interface NSTextTab : NSObject <NSCopying, NSCoding, NSSecureCoding>
+ (NSCharacterSet *)columnTerminatorsForLocale:(nullable NSLocale *)aLocale;
- (instancetype)initWithTextAlignment:(NSTextAlignment)alignment location:(CGFloat)loc options:(NSDictionary<NSTextTabOptionKey, id> *)options NS_DESIGNATED_INITIALIZER;
@property (readonly, nonatomic) NSTextAlignment alignment;
@property (readonly, nonatomic) CGFloat location;
@property (readonly, nonatomic) NSDictionary<NSTextTabOptionKey, id> *options;
@end
UIKIT_EXTERN NS_SWIFT_SENDABLE
API_AVAILABLE(ios(6.0))
@interface NSParagraphStyle : NSObject <NSCopying, NSMutableCopying, NSSecureCoding>
@property (class, readonly, copy, nonatomic) NSParagraphStyle *defaultParagraphStyle;
+ (NSWritingDirection)defaultWritingDirectionForLanguage:(nullable NSString *)languageName;
@property (readonly, nonatomic) CGFloat lineSpacing;
@property (readonly, nonatomic) CGFloat paragraphSpacing;
@property (readonly, nonatomic) NSTextAlignment alignment;
@property (readonly, nonatomic) CGFloat headIndent;
@property (readonly, nonatomic) CGFloat tailIndent;
@property (readonly, nonatomic) CGFloat firstLineHeadIndent;
@property (readonly, nonatomic) CGFloat minimumLineHeight;
@property (readonly, nonatomic) CGFloat maximumLineHeight;
@property (readonly, nonatomic) NSLineBreakMode lineBreakMode;
@property (readonly, nonatomic) NSWritingDirection baseWritingDirection;
@property (readonly, nonatomic) CGFloat lineHeightMultiple;
@property (readonly, nonatomic) CGFloat paragraphSpacingBefore;
@property (readonly, nonatomic) float hyphenationFactor;
@property (readonly, nonatomic) BOOL usesDefaultHyphenation API_AVAILABLE(ios(15.0));
@property (readonly, copy, nonatomic) NSArray<NSTextTab *> *tabStops API_AVAILABLE(ios(7.0));
@property (readonly, nonatomic) CGFloat defaultTabInterval API_AVAILABLE(ios(7.0));
@property (readonly, nonatomic) BOOL allowsDefaultTighteningForTruncation API_AVAILABLE(ios(9.0));
@property (readonly, nonatomic) NSLineBreakStrategy lineBreakStrategy API_AVAILABLE(ios(9.0));
@end
UIKIT_EXTERN
API_AVAILABLE(ios(6.0))
@interface NSMutableParagraphStyle : NSParagraphStyle
@property (nonatomic) CGFloat lineSpacing;
@property (nonatomic) CGFloat paragraphSpacing;
@property (nonatomic) NSTextAlignment alignment;
@property (nonatomic) CGFloat firstLineHeadIndent;
@property (nonatomic) CGFloat headIndent;
@property (nonatomic) CGFloat tailIndent;
@property (nonatomic) NSLineBreakMode lineBreakMode;
@property (nonatomic) CGFloat minimumLineHeight;
@property (nonatomic) CGFloat maximumLineHeight;
@property (nonatomic) NSWritingDirection baseWritingDirection;
@property (nonatomic) CGFloat lineHeightMultiple;
@property (nonatomic) CGFloat paragraphSpacingBefore;
@property (nonatomic) float hyphenationFactor;
@property (nonatomic) BOOL usesDefaultHyphenation API_AVAILABLE(ios(15.0));
@property (null_resettable, copy, nonatomic) NSArray<NSTextTab *> *tabStops API_AVAILABLE(ios(7.0));
@property (nonatomic) CGFloat defaultTabInterval API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL allowsDefaultTighteningForTruncation API_AVAILABLE(ios(9.0));
@property (nonatomic) NSLineBreakStrategy lineBreakStrategy API_AVAILABLE(ios(9.0));
- (void)addTabStop:(NSTextTab *)anObject API_AVAILABLE(ios(9.0));
- (void)removeTabStop:(NSTextTab *)anObject API_AVAILABLE(ios(9.0));
- (void)setParagraphStyle:(NSParagraphStyle *)obj API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
