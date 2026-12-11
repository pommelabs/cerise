/* cerise: UITextView. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIScrollView.h>
#import <UIKit/UIStringDrawing.h>
#import <UIKit/UITextInput.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIAction.h>
#import <UIKit/UIDataDetectors.h>
#import <UIKit/UIContentSizeCategoryAdjusting.h>
#import <UIKit/NSTextContainer.h>
#import <UIKit/NSLayoutManager.h>
#import <UIKit/NSTextStorage.h>
NS_ASSUME_NONNULL_BEGIN
@class UIFont, UIColor, UITextView, NSTextContainer, NSLayoutManager, NSTextStorage, NSTextAttachment;
NS_SWIFT_UI_ACTOR
typedef NS_ENUM(NSInteger, UITextItemInteraction) {
    UITextItemInteractionInvokeDefaultAction = 0,
    UITextItemInteractionPresentActions,
    UITextItemInteractionPreview,
};
typedef NS_ENUM(NSInteger, UITextItemContentType) {
    UITextItemContentTypeLink = 0,
    UITextItemContentTypeTextAttachment = 1,
    UITextItemContentTypeTag = 2,
} API_AVAILABLE(ios(17.0));
UIKIT_EXTERN API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@interface UITextItem : NSObject
@property (nonatomic, readonly) UITextItemContentType contentType;
@property (nonatomic, readonly) NSRange range;
@property (nonatomic, nullable, readonly) NSURL *link;
@property (nonatomic, nullable, readonly) NSTextAttachment *textAttachment;
@property (nonatomic, nullable, readonly) NSString *tagIdentifier;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
@protocol UITextViewDelegate <NSObject, UIScrollViewDelegate>
@optional
- (BOOL)textViewShouldBeginEditing:(UITextView *)textView;
- (BOOL)textViewShouldEndEditing:(UITextView *)textView;
- (void)textViewDidBeginEditing:(UITextView *)textView;
- (void)textViewDidEndEditing:(UITextView *)textView;
- (BOOL)textView:(UITextView *)textView shouldChangeTextInRange:(NSRange)range replacementText:(NSString *)text;
- (void)textViewDidChange:(UITextView *)textView;
- (void)textViewDidChangeSelection:(UITextView *)textView;
- (BOOL)textView:(UITextView *)textView shouldInteractWithURL:(NSURL *)URL inRange:(NSRange)characterRange API_DEPRECATED_WITH_REPLACEMENT("textView:shouldInteractWithURL:inRange:interaction:", ios(7.0, 10.0));
- (BOOL)textView:(UITextView *)textView shouldInteractWithTextAttachment:(NSTextAttachment *)textAttachment inRange:(NSRange)characterRange API_DEPRECATED_WITH_REPLACEMENT("textView:shouldInteractWithTextAttachment:inRange:interaction:", ios(7.0, 10.0));
- (BOOL)textView:(UITextView *)textView shouldInteractWithURL:(NSURL *)URL inRange:(NSRange)characterRange interaction:(UITextItemInteraction)interaction API_DEPRECATED("Use textView:primaryActionForTextItem:defaultAction: instead", ios(10.0, 17.0));
- (BOOL)textView:(UITextView *)textView shouldInteractWithTextAttachment:(NSTextAttachment *)textAttachment inRange:(NSRange)characterRange interaction:(UITextItemInteraction)interaction API_DEPRECATED("Use textView:primaryActionForTextItem:defaultAction: instead", ios(10.0, 17.0));
- (nullable UIAction *)textView:(UITextView *)textView primaryActionForTextItem:(UITextItem *)textItem defaultAction:(UIAction *)defaultAction __attribute__((availability(ios,introduced=17.0)));
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UITextView : UIScrollView <UITextInput, UIContentSizeCategoryAdjusting>
- (instancetype)initWithFrame:(CGRect)frame textContainer:(nullable NSTextContainer *)textContainer NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(7.0));
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
+ (instancetype)textViewUsingTextLayoutManager:(BOOL)usingTextLayoutManager API_AVAILABLE(ios(16.0));
@property (nullable, nonatomic, weak) id <UITextViewDelegate> delegate;
@property (null_resettable, nonatomic, copy) NSString *text;
@property (nullable, nonatomic, strong) UIFont *font;
@property (nullable, nonatomic, strong) UIColor *textColor;
@property (nonatomic) NSTextAlignment textAlignment;
@property (nonatomic) NSRange selectedRange;
- (void)scrollRangeToVisible:(NSRange)range;
@property (nonatomic, getter=isEditable) BOOL editable;
@property (nonatomic, getter=isSelectable) BOOL selectable API_AVAILABLE(ios(7.0));
@property (nonatomic) UIDataDetectorTypes dataDetectorTypes;
@property (nonatomic) BOOL allowsEditingTextAttributes API_AVAILABLE(ios(6.0));
@property (null_resettable, copy) NSAttributedString *attributedText API_AVAILABLE(ios(6.0));
@property (nonatomic, copy) NSDictionary<NSAttributedStringKey, id> *typingAttributes API_AVAILABLE(ios(6.0));
@property (nullable, readwrite, strong) UIView *inputView;
@property (nullable, readwrite, strong) UIView *inputAccessoryView;
@property (nonatomic) BOOL clearsOnInsertion API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) NSTextContainer *textContainer API_AVAILABLE(ios(7.0));
@property (nonatomic, assign) UIEdgeInsets textContainerInset API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) NSLayoutManager *layoutManager API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, strong) NSTextStorage *textStorage API_AVAILABLE(ios(7.0));
@property (null_resettable, nonatomic, copy) NSDictionary<NSAttributedStringKey, id> *linkTextAttributes API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL usesStandardTextScaling API_AVAILABLE(ios(13.0));
@end
UIKIT_EXTERN NSNotificationName const UITextViewTextDidBeginEditingNotification;
UIKIT_EXTERN NSNotificationName const UITextViewTextDidChangeNotification;
UIKIT_EXTERN NSNotificationName const UITextViewTextDidEndEditingNotification;
NS_ASSUME_NONNULL_END
