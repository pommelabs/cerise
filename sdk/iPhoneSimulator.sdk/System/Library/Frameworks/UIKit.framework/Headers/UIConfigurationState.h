/* cerise: configuration states and the transformers configurations use. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSAttributedString.h>
NS_ASSUME_NONNULL_BEGIN
@class UITraitCollection, UIColor;
typedef NSString *UIConfigurationStateCustomKey NS_TYPED_EXTENSIBLE_ENUM;
NS_SWIFT_UI_ACTOR
@protocol UIConfigurationState <NSObject, NSCopying, NSSecureCoding>
- (instancetype)initWithTraitCollection:(UITraitCollection *)traitCollection;
@property (nonatomic, strong) UITraitCollection *traitCollection;
- (nullable id)customStateForKey:(UIConfigurationStateCustomKey)key;
- (void)setCustomState:(nullable id)customState forKey:(UIConfigurationStateCustomKey)key;
- (nullable id)objectForKeyedSubscript:(UIConfigurationStateCustomKey)key;
- (void)setObject:(nullable id)obj forKeyedSubscript:(UIConfigurationStateCustomKey)key;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIViewConfigurationState : NSObject <UIConfigurationState>
- (instancetype)initWithTraitCollection:(UITraitCollection *)traitCollection NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, strong) UITraitCollection *traitCollection;
@property (nonatomic, getter=isDisabled) BOOL disabled;
@property (nonatomic, getter=isHighlighted) BOOL highlighted;
@property (nonatomic, getter=isSelected) BOOL selected;
@property (nonatomic, getter=isFocused) BOOL focused;
@property (nonatomic, getter=isPinned) BOOL pinned API_AVAILABLE(ios(18.0));
@end
typedef NS_ENUM(NSInteger, UICellConfigurationDragState) {
    UICellConfigurationDragStateNone,
    UICellConfigurationDragStateLifting,
    UICellConfigurationDragStateDragging,
};
typedef NS_ENUM(NSInteger, UICellConfigurationDropState) {
    UICellConfigurationDropStateNone,
    UICellConfigurationDropStateNotTargeted,
    UICellConfigurationDropStateTargeted,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UICellConfigurationState : UIViewConfigurationState
@property (nonatomic, getter=isEditing) BOOL editing;
@property (nonatomic, getter=isExpanded) BOOL expanded;
@property (nonatomic, getter=isSwiped) BOOL swiped;
@property (nonatomic, getter=isReordering) BOOL reordering;
@property (nonatomic) UICellConfigurationDragState cellDragState;
@property (nonatomic) UICellConfigurationDropState cellDropState;
@end
typedef UIColor * _Nonnull (^UIConfigurationColorTransformer)(UIColor *color) NS_SWIFT_NAME(UIConfigurationColorTransformer.Transformer);
UIKIT_EXTERN const UIConfigurationColorTransformer UIConfigurationColorTransformerGrayscale API_AVAILABLE(ios(14.0));
UIKIT_EXTERN const UIConfigurationColorTransformer UIConfigurationColorTransformerPreferredTint API_AVAILABLE(ios(14.0));
UIKIT_EXTERN const UIConfigurationColorTransformer UIConfigurationColorTransformerMonochromeTint API_AVAILABLE(ios(14.0));
typedef NSDictionary<NSAttributedStringKey, id> * _Nonnull (^UIConfigurationTextAttributesTransformer)(NSDictionary<NSAttributedStringKey, id> *textAttributes);
@protocol UIContentView;
@class UIView;
NS_SWIFT_UI_ACTOR
@protocol UIContentConfiguration <NSObject, NSCopying>
- (__kindof UIView<UIContentView> *)makeContentView;
- (instancetype)updatedConfigurationForState:(id<UIConfigurationState>)state;
@end
NS_SWIFT_UI_ACTOR
@protocol UIContentView <NSObject>
@property (nonatomic, copy) id<UIContentConfiguration> configuration;
@optional
- (BOOL)supportsConfiguration:(id<UIContentConfiguration>)configuration;
@end
NS_ASSUME_NONNULL_END
