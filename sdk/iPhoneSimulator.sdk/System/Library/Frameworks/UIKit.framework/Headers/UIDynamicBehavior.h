/* cerise: UIDynamicBehavior (UIDynamicItem only). */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIBezierPath;
typedef NSUInteger UIDynamicItemCollisionBoundsType; /* enumerators await measurement */
@protocol UIDynamicItem <NSObject>
@property (nonatomic, readwrite) CGPoint center;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readwrite) CGAffineTransform transform;
@optional
@property (nonatomic, readonly) UIDynamicItemCollisionBoundsType collisionBoundsType;
@property (nonatomic, readonly) UIBezierPath *collisionBoundingPath;
@end
NS_ASSUME_NONNULL_END
