/* cerise: UITextInput. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UITextInputTraits.h>
#import <UIKit/UIResponder.h>
#import <UIKit/NSParagraphStyle.h>
NS_ASSUME_NONNULL_BEGIN
@class UITextPosition, UITextRange, UITextSelectionRect, UIView;
@protocol UITextInputTokenizer, UITextInputDelegate;
typedef NS_ENUM(NSInteger, UITextStorageDirection) {
    UITextStorageDirectionForward = 0,
    UITextStorageDirectionBackward = 1,
};
typedef NS_ENUM(NSInteger, UITextLayoutDirection) {
    UITextLayoutDirectionRight = 2,
    UITextLayoutDirectionLeft = 3,
    UITextLayoutDirectionUp = 4,
    UITextLayoutDirectionDown = 5,
};
typedef NSInteger UITextDirection NS_TYPED_ENUM;
typedef NS_ENUM(NSInteger, UITextGranularity) {
    UITextGranularityCharacter = 0,
    UITextGranularityWord = 1,
    UITextGranularitySentence = 2,
    UITextGranularityParagraph = 3,
    UITextGranularityLine = 4,
    UITextGranularityDocument = 5,
};
typedef NS_ENUM(NSInteger, UITextAlternativeStyle) {
    UITextAlternativeStyleNone = 0,
    UITextAlternativeStyleLowConfidence = 1,
};
UIKIT_EXTERN API_AVAILABLE(ios(5.1)) NS_SWIFT_UI_ACTOR
@interface UIDictationPhrase : NSObject
@property (nonatomic, readonly) NSString *text;
@property (nullable, nonatomic, readonly) NSArray<NSString *> *alternativeInterpretations;
@end
NS_SWIFT_UI_ACTOR
@protocol UIKeyInput <UITextInputTraits>
@property (nonatomic, readonly) BOOL hasText;
- (void)insertText:(NSString *)text;
- (void)deleteBackward;
@end
NS_SWIFT_UI_ACTOR
@protocol UITextInput <UIKeyInput>
@required
- (nullable NSString *)textInRange:(UITextRange *)range;
- (void)replaceRange:(UITextRange *)range withText:(NSString *)text;
@property (nullable, readwrite, copy) UITextRange *selectedTextRange;
@property (nullable, nonatomic, readonly) UITextRange *markedTextRange;
@property (nullable, nonatomic, copy) NSDictionary<NSAttributedStringKey, id> *markedTextStyle;
- (void)setMarkedText:(nullable NSString *)markedText selectedRange:(NSRange)selectedRange;
- (void)unmarkText;
@property (nonatomic, readonly) UITextPosition *beginningOfDocument;
@property (nonatomic, readonly) UITextPosition *endOfDocument;
- (nullable UITextRange *)textRangeFromPosition:(UITextPosition *)fromPosition toPosition:(UITextPosition *)toPosition;
- (nullable UITextPosition *)positionFromPosition:(UITextPosition *)position offset:(NSInteger)offset;
- (nullable UITextPosition *)positionFromPosition:(UITextPosition *)position inDirection:(UITextLayoutDirection)direction offset:(NSInteger)offset;
- (NSComparisonResult)comparePosition:(UITextPosition *)position toPosition:(UITextPosition *)other;
- (NSInteger)offsetFromPosition:(UITextPosition *)from toPosition:(UITextPosition *)toPosition;
@property (nullable, nonatomic, weak) id <UITextInputDelegate> inputDelegate;
@property (nonatomic, readonly) id <UITextInputTokenizer> tokenizer;
- (nullable UITextPosition *)positionWithinRange:(UITextRange *)range farthestInDirection:(UITextLayoutDirection)direction;
- (nullable UITextRange *)characterRangeByExtendingPosition:(UITextPosition *)position inDirection:(UITextLayoutDirection)direction;
- (NSWritingDirection)baseWritingDirectionForPosition:(UITextPosition *)position inDirection:(UITextStorageDirection)direction;
- (void)setBaseWritingDirection:(NSWritingDirection)writingDirection forRange:(UITextRange *)range;
- (CGRect)firstRectForRange:(UITextRange *)range;
- (CGRect)caretRectForPosition:(UITextPosition *)position;
- (NSArray<UITextSelectionRect *> *)selectionRectsForRange:(UITextRange *)range;
- (nullable UITextPosition *)closestPositionToPoint:(CGPoint)point;
- (nullable UITextPosition *)closestPositionToPoint:(CGPoint)point withinRange:(UITextRange *)range;
- (nullable UITextRange *)characterRangeAtPoint:(CGPoint)point;
@optional
- (BOOL)shouldChangeTextInRange:(UITextRange *)range replacementText:(NSString *)text;
- (nullable NSDictionary<NSAttributedStringKey, id> *)textStylingAtPosition:(UITextPosition *)position inDirection:(UITextStorageDirection)direction;
- (nullable UITextPosition *)positionWithinRange:(UITextRange *)range atCharacterOffset:(NSInteger)offset;
- (NSInteger)characterOffsetOfPosition:(UITextPosition *)position withinRange:(UITextRange *)range;
@property (nonatomic, readonly) __kindof UIView *textInputView;
@property (nonatomic) UITextStorageDirection selectionAffinity;
- (void)insertDictationResult:(NSArray<UIDictationPhrase *> *)dictationResult;
- (void)dictationRecordingDidEnd;
- (void)dictationRecognitionFailed;
- (void)beginFloatingCursorAtPoint:(CGPoint)point;
- (void)updateFloatingCursorAtPoint:(CGPoint)point;
- (void)endFloatingCursor;
@end
UIKIT_EXTERN NSString *const UITextInputTextBackgroundColorKey API_DEPRECATED("", ios(3.2, 8.0));
UIKIT_EXTERN NSString *const UITextInputTextColorKey API_DEPRECATED("", ios(3.2, 8.0));
UIKIT_EXTERN NSString *const UITextInputTextFontKey API_DEPRECATED("", ios(3.2, 8.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UITextPosition : NSObject
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UITextRange : NSObject
@property (nonatomic, readonly, getter=isEmpty) BOOL empty;
@property (nonatomic, readonly) UITextPosition *start;
@property (nonatomic, readonly) UITextPosition *end;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(6.0))
@interface UITextSelectionRect : NSObject
@property (nonatomic, readonly) CGRect rect;
@property (nonatomic, readonly) NSWritingDirection writingDirection;
@property (nonatomic, readonly) BOOL containsStart;
@property (nonatomic, readonly) BOOL containsEnd;
@property (nonatomic, readonly) BOOL isVertical;
@end
@protocol UITextInputDelegate <NSObject>
- (void)selectionWillChange:(nullable id <UITextInput>)textInput;
- (void)selectionDidChange:(nullable id <UITextInput>)textInput;
- (void)textWillChange:(nullable id <UITextInput>)textInput;
- (void)textDidChange:(nullable id <UITextInput>)textInput;
@end
@protocol UITextInputTokenizer <NSObject>
@required
- (nullable UITextRange *)rangeEnclosingPosition:(UITextPosition *)position withGranularity:(UITextGranularity)granularity inDirection:(UITextDirection)direction;
- (BOOL)isPosition:(UITextPosition *)position atBoundary:(UITextGranularity)granularity inDirection:(UITextDirection)direction;
- (nullable UITextPosition *)positionFromPosition:(UITextPosition *)position toBoundary:(UITextGranularity)granularity inDirection:(UITextDirection)direction;
- (BOOL)isPosition:(UITextPosition *)position withinTextUnit:(UITextGranularity)granularity inDirection:(UITextDirection)direction;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(3.2))
@interface UITextInputStringTokenizer : NSObject <UITextInputTokenizer>
- (instancetype)initWithTextInput:(UIResponder <UITextInput> *)textInput;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(4.2))
@interface UITextInputMode : NSObject <NSSecureCoding>
@property (nullable, nonatomic, readonly, strong) NSString *primaryLanguage;
@property (class, nonatomic, readonly) NSArray<UITextInputMode *> *activeInputModes;
@end
UIKIT_EXTERN NSNotificationName const UITextInputCurrentInputModeDidChangeNotification NS_SWIFT_NAME(UITextInputMode.currentInputModeDidChangeNotification) API_AVAILABLE(ios(4.2));
NS_ASSUME_NONNULL_END
