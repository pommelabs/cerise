/* cerise: NSAttributedString (UIKit additions). */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSText.h>
NS_ASSUME_NONNULL_BEGIN
@class NSTextAttachment, NSAttributedString;
UIKIT_EXTERN NSAttributedStringKey const NSFontAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSParagraphStyleAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSForegroundColorAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSBackgroundColorAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSLigatureAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSKernAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSTrackingAttributeName API_AVAILABLE(ios(14.0));
UIKIT_EXTERN NSAttributedStringKey const NSStrikethroughStyleAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSUnderlineStyleAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSStrokeColorAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSStrokeWidthAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSShadowAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSTextEffectAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSAttachmentAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSLinkAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSBaselineOffsetAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSUnderlineColorAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSStrikethroughColorAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSObliquenessAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSExpansionAttributeName API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringKey const NSWritingDirectionAttributeName API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringKey const NSVerticalGlyphFormAttributeName API_AVAILABLE(ios(7.0));
typedef NS_OPTIONS(NSInteger, NSUnderlineStyle) {
    NSUnderlineStyleNone = 0,
    NSUnderlineStylePatternSolid = 0,
    NSUnderlineStyleSingle = 1,
    NSUnderlineStyleThick = 2,
    NSUnderlineStyleDouble = 9,
    NSUnderlineStylePatternDot = 0x100,
    NSUnderlineStylePatternDash = 0x200,
    NSUnderlineStylePatternDashDot = 768,
    NSUnderlineStylePatternDashDotDot = 0x400,
    NSUnderlineStyleByWord = 0x8000,
};
/* The patterns' names before iOS 13. */
static const NSUnderlineStyle NSUnderlinePatternSolid API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStylePatternSolid", ios(7.0, 13.0)) = NSUnderlineStylePatternSolid;
static const NSUnderlineStyle NSUnderlinePatternDot API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStylePatternDot", ios(7.0, 13.0)) = NSUnderlineStylePatternDot;
static const NSUnderlineStyle NSUnderlinePatternDash API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStylePatternDash", ios(7.0, 13.0)) = NSUnderlineStylePatternDash;
static const NSUnderlineStyle NSUnderlinePatternDashDot API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStylePatternDashDot", ios(7.0, 13.0)) = NSUnderlineStylePatternDashDot;
static const NSUnderlineStyle NSUnderlinePatternDashDotDot API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStylePatternDashDotDot", ios(7.0, 13.0)) = NSUnderlineStylePatternDashDotDot;
static const NSUnderlineStyle NSUnderlineByWord API_DEPRECATED_WITH_REPLACEMENT("NSUnderlineStyleByWord", ios(7.0, 13.0)) = NSUnderlineStyleByWord;
typedef NS_ENUM(NSInteger, NSWritingDirectionFormatType) {
    NSWritingDirectionEmbedding = 0,
    NSWritingDirectionOverride = 2,
};
typedef NSString *NSTextEffectStyle NS_TYPED_ENUM;
UIKIT_EXTERN NSTextEffectStyle const NSTextEffectLetterpressStyle API_AVAILABLE(ios(7.0));
typedef NSString *NSAttributedStringDocumentType NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentType const NSPlainTextDocumentType API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringDocumentType const NSRTFTextDocumentType API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringDocumentType const NSRTFDTextDocumentType API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringDocumentType const NSHTMLTextDocumentType API_AVAILABLE(ios(7.0));
typedef NSString *NSAttributedStringDocumentAttributeKey NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSDocumentTypeDocumentAttribute API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSCharacterEncodingDocumentAttribute API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSDefaultAttributesDocumentAttribute API_AVAILABLE(ios(6.0));
typedef NSString *NSAttributedStringDocumentReadingOptionKey NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSDocumentTypeDocumentOption API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSDefaultAttributesDocumentOption API_AVAILABLE(ios(6.0));
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSCharacterEncodingDocumentOption API_AVAILABLE(ios(6.0));
@interface NSAttributedString (NSAttributedStringDocumentFormats)
- (nullable instancetype)initWithURL:(NSURL *)url options:(NSDictionary<NSAttributedStringDocumentReadingOptionKey, id> *)options documentAttributes:(NSDictionary<NSAttributedStringDocumentAttributeKey, id> * _Nullable * _Nullable)dict error:(NSError **)error API_AVAILABLE(ios(9.0));
- (nullable instancetype)initWithData:(NSData *)data options:(NSDictionary<NSAttributedStringDocumentReadingOptionKey, id> *)options documentAttributes:(NSDictionary<NSAttributedStringDocumentAttributeKey, id> * _Nullable * _Nullable)dict error:(NSError **)error API_AVAILABLE(ios(7.0));
- (nullable NSData *)dataFromRange:(NSRange)range documentAttributes:(NSDictionary<NSAttributedStringDocumentAttributeKey, id> *)dict error:(NSError **)error API_AVAILABLE(ios(7.0));
@end
@interface NSAttributedString (NSAttributedStringKitAdditions)
- (BOOL)containsAttachmentsInRange:(NSRange)range API_AVAILABLE(ios(9.0));
@end
@interface NSMutableAttributedString (NSAttributedStringKitAdditions)
- (void)fixAttributesInRange:(NSRange)range API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
