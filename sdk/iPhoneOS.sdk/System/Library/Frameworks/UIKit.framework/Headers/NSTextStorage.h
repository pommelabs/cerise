/* cerise: NSTextStorage. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSAttributedString.h>
NS_ASSUME_NONNULL_BEGIN
@class NSLayoutManager;
@protocol NSTextStorageDelegate;
typedef NS_OPTIONS(NSUInteger, NSTextStorageEditActions) {
    NSTextStorageEditedAttributes = 1,
    NSTextStorageEditedCharacters = 2,
};
UIKIT_EXTERN
API_AVAILABLE(ios(7.0))
@interface NSTextStorage : NSMutableAttributedString <NSSecureCoding>
@property (readonly, copy, nonatomic) NSArray<NSLayoutManager *> *layoutManagers;
- (void)addLayoutManager:(NSLayoutManager *)aLayoutManager;
- (void)removeLayoutManager:(NSLayoutManager *)aLayoutManager;
@property (readonly, nonatomic) NSTextStorageEditActions editedMask;
@property (readonly, nonatomic) NSRange editedRange;
@property (readonly, nonatomic) NSInteger changeInLength;
@property (nullable, weak, nonatomic) id <NSTextStorageDelegate> delegate;
- (void)edited:(NSTextStorageEditActions)editedMask range:(NSRange)editedRange changeInLength:(NSInteger)delta;
- (void)processEditing;
@property (readonly, nonatomic) BOOL fixesAttributesLazily;
- (void)invalidateAttributesInRange:(NSRange)range;
- (void)ensureAttributesAreFixedInRange:(NSRange)range;
@end
@protocol NSTextStorageDelegate <NSObject>
@optional
- (void)textStorage:(NSTextStorage *)textStorage willProcessEditing:(NSTextStorageEditActions)editedMask range:(NSRange)editedRange changeInLength:(NSInteger)delta;
- (void)textStorage:(NSTextStorage *)textStorage didProcessEditing:(NSTextStorageEditActions)editedMask range:(NSRange)editedRange changeInLength:(NSInteger)delta;
@end
UIKIT_EXTERN NSNotificationName const NSTextStorageWillProcessEditingNotification API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSNotificationName const NSTextStorageDidProcessEditingNotification API_AVAILABLE(ios(7.0));
NS_ASSUME_NONNULL_END
