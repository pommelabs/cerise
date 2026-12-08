/* cerise: NSAttributedString. */
#import <Foundation/NSString.h>
#import <Foundation/NSDictionary.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *NSAttributedStringKey NS_TYPED_EXTENSIBLE_ENUM;
API_AVAILABLE(ios(3.2))
@interface NSAttributedString : NSObject <NSCopying, NSMutableCopying, NSSecureCoding>
@property (readonly, copy) NSString *string;
- (NSDictionary<NSAttributedStringKey, id> *)attributesAtIndex:(NSUInteger)location effectiveRange:(nullable NSRangePointer)range;
@end
typedef NS_OPTIONS(NSUInteger, NSAttributedStringEnumerationOptions) {
    NSAttributedStringEnumerationReverse = 2,
    NSAttributedStringEnumerationLongestEffectiveRangeNotRequired = 0x100000,
};
@interface NSAttributedString (NSExtendedAttributedString)
@property (readonly) NSUInteger length;
- (nullable id)attribute:(NSAttributedStringKey)attrName atIndex:(NSUInteger)location effectiveRange:(nullable NSRangePointer)range;
- (NSAttributedString *)attributedSubstringFromRange:(NSRange)range;
- (NSDictionary<NSAttributedStringKey, id> *)attributesAtIndex:(NSUInteger)location longestEffectiveRange:(nullable NSRangePointer)range inRange:(NSRange)rangeLimit;
- (nullable id)attribute:(NSAttributedStringKey)attrName atIndex:(NSUInteger)location longestEffectiveRange:(nullable NSRangePointer)range inRange:(NSRange)rangeLimit;
- (BOOL)isEqualToAttributedString:(NSAttributedString *)other;
- (instancetype)initWithString:(NSString *)str;
- (instancetype)initWithString:(NSString *)str attributes:(nullable NSDictionary<NSAttributedStringKey, id> *)attrs;
- (instancetype)initWithAttributedString:(NSAttributedString *)attrStr;
- (void)enumerateAttributesInRange:(NSRange)enumerationRange options:(NSAttributedStringEnumerationOptions)opts usingBlock:(void (NS_NOESCAPE ^)(NSDictionary<NSAttributedStringKey, id> *attrs, NSRange range, BOOL *stop))block API_AVAILABLE(ios(4.0));
- (void)enumerateAttribute:(NSAttributedStringKey)attrName inRange:(NSRange)enumerationRange options:(NSAttributedStringEnumerationOptions)opts usingBlock:(void (NS_NOESCAPE ^)(id _Nullable value, NSRange range, BOOL *stop))block API_AVAILABLE(ios(4.0));
@end
API_AVAILABLE(ios(3.2))
@interface NSMutableAttributedString : NSAttributedString
- (void)replaceCharactersInRange:(NSRange)range withString:(NSString *)str;
- (void)setAttributes:(nullable NSDictionary<NSAttributedStringKey, id> *)attrs range:(NSRange)range;
@end
@interface NSMutableAttributedString (NSExtendedMutableAttributedString)
@property (readonly, retain) NSMutableString *mutableString;
- (void)addAttribute:(NSAttributedStringKey)name value:(id)value range:(NSRange)range;
- (void)addAttributes:(NSDictionary<NSAttributedStringKey, id> *)attrs range:(NSRange)range;
- (void)removeAttribute:(NSAttributedStringKey)name range:(NSRange)range;
- (void)replaceCharactersInRange:(NSRange)range withAttributedString:(NSAttributedString *)attrString;
- (void)insertAttributedString:(NSAttributedString *)attrString atIndex:(NSUInteger)loc;
- (void)appendAttributedString:(NSAttributedString *)attrString;
- (void)deleteCharactersInRange:(NSRange)range;
- (void)setAttributedString:(NSAttributedString *)attrString;
- (void)beginEditing;
- (void)endEditing;
@end
typedef NS_OPTIONS(NSUInteger, NSInlinePresentationIntent) {
    NSInlinePresentationIntentEmphasized = 1 << 0,
    NSInlinePresentationIntentStronglyEmphasized = 1 << 1,
    NSInlinePresentationIntentCode = 1 << 2,
    NSInlinePresentationIntentStrikethrough = 1 << 5,
    NSInlinePresentationIntentSoftBreak = 1 << 6,
    NSInlinePresentationIntentLineBreak = 1 << 7,
    NSInlinePresentationIntentInlineHTML = 1 << 8,
    NSInlinePresentationIntentBlockHTML = 1 << 9,
} NS_SWIFT_NAME(InlinePresentationIntent);
FOUNDATION_EXPORT NSAttributedStringKey const NSInlinePresentationIntentAttributeName NS_SWIFT_NAME(inlinePresentationIntent) API_AVAILABLE(ios(15.0));
FOUNDATION_EXPORT NSAttributedStringKey const NSAlternateDescriptionAttributeName NS_SWIFT_NAME(alternateDescription) API_AVAILABLE(ios(15.0));
FOUNDATION_EXPORT NSAttributedStringKey const NSImageURLAttributeName NS_SWIFT_NAME(imageURL) API_AVAILABLE(ios(15.0));
FOUNDATION_EXPORT NSAttributedStringKey const NSLanguageIdentifierAttributeName NS_SWIFT_NAME(languageIdentifier) API_AVAILABLE(ios(15.0));
NS_ASSUME_NONNULL_END
