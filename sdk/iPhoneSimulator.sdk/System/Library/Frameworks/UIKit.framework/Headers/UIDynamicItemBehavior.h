/* cerise: UIDynamicItemBehavior, from Apple's public UIKit documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIDynamicBehavior.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(7.0)) NS_SWIFT_UI_ACTOR
@interface UIDynamicItemBehavior : UIDynamicBehavior
- (instancetype)initWithItems:(NSArray<id<UIDynamicItem>> *)items NS_DESIGNATED_INITIALIZER;
- (void)addItem:(id<UIDynamicItem>)item;
- (void)removeItem:(id<UIDynamicItem>)item;
@property (nonatomic, readonly, copy) NSArray<id<UIDynamicItem>> *items;
@property (nonatomic, readwrite) CGFloat elasticity;
@property (nonatomic, readwrite) CGFloat friction;
@property (nonatomic, readwrite) CGFloat density;
@property (nonatomic, readwrite) CGFloat resistance;
@property (nonatomic, readwrite) CGFloat angularResistance;
@property (nonatomic, readwrite) CGFloat charge API_AVAILABLE(ios(9.0));
@property (nonatomic, getter=isAnchored) BOOL anchored API_AVAILABLE(ios(9.0));
@property (nonatomic, readwrite) BOOL allowsRotation;
- (void)addLinearVelocity:(CGPoint)velocity forItem:(id<UIDynamicItem>)item;
- (CGPoint)linearVelocityForItem:(id<UIDynamicItem>)item;
- (void)addAngularVelocity:(CGFloat)velocity forItem:(id<UIDynamicItem>)item;
- (CGFloat)angularVelocityForItem:(id<UIDynamicItem>)item;
@end
NS_ASSUME_NONNULL_END
