/* cerise: NSAttributedString (UIKit additions). */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSText.h>
NS_ASSUME_NONNULL_BEGIN
@class NSTextAttachment, NSAttributedString;
UIKIT_EXTERN NSAttributedStringKey const NSFontAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSParagraphStyleAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSForegroundColorAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSBackgroundColorAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSLigatureAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSKernAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSTrackingAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSStrikethroughStyleAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSUnderlineStyleAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSStrokeColorAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSStrokeWidthAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSShadowAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSTextEffectAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSAttachmentAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSLinkAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSBaselineOffsetAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSUnderlineColorAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSStrikethroughColorAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSObliquenessAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSExpansionAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSWritingDirectionAttributeName;
UIKIT_EXTERN NSAttributedStringKey const NSVerticalGlyphFormAttributeName;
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
typedef NS_ENUM(NSInteger, NSWritingDirectionFormatType) {
    NSWritingDirectionEmbedding = 0,
    NSWritingDirectionOverride = 2,
};
typedef NSString *NSTextEffectStyle NS_TYPED_ENUM;
UIKIT_EXTERN NSTextEffectStyle const NSTextEffectLetterpressStyle;
typedef NSString *NSAttributedStringDocumentType NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentType const NSPlainTextDocumentType;
UIKIT_EXTERN NSAttributedStringDocumentType const NSRTFTextDocumentType;
UIKIT_EXTERN NSAttributedStringDocumentType const NSRTFDTextDocumentType;
UIKIT_EXTERN NSAttributedStringDocumentType const NSHTMLTextDocumentType;
typedef NSString *NSAttributedStringDocumentAttributeKey NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSDocumentTypeDocumentAttribute;
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSCharacterEncodingDocumentAttribute;
UIKIT_EXTERN NSAttributedStringDocumentAttributeKey const NSDefaultAttributesDocumentAttribute;
typedef NSString *NSAttributedStringDocumentReadingOptionKey NS_TYPED_EXTENSIBLE_ENUM;
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSDocumentTypeDocumentOption;
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSDefaultAttributesDocumentOption;
UIKIT_EXTERN NSAttributedStringDocumentReadingOptionKey const NSCharacterEncodingDocumentOption;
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
