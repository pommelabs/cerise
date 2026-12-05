/* cerise: the compositional layout of a collection view, which builds
   sections from groups of items with sizes relative to their container
   (Apple's "Composing layouts" documentation describes the model). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UICollectionViewLayout.h>
#import <UIKit/UIDynamicBehavior.h>
#import <QuartzCore/CATransform3D.h>

NS_ASSUME_NONNULL_BEGIN

@class NSCollectionLayoutSection, NSCollectionLayoutGroup, NSCollectionLayoutItem,
    NSCollectionLayoutSize, NSCollectionLayoutDimension, NSCollectionLayoutSpacing,
    NSCollectionLayoutEdgeSpacing, NSCollectionLayoutSupplementaryItem,
    NSCollectionLayoutBoundarySupplementaryItem, NSCollectionLayoutDecorationItem,
    NSCollectionLayoutAnchor, NSCollectionLayoutGroupCustomItem,
    UICollectionLayoutListConfiguration, UITraitCollection;
@protocol NSCollectionLayoutEnvironment, NSCollectionLayoutContainer, NSCollectionLayoutVisibleItem;

typedef NS_ENUM(NSInteger, NSRectAlignment) {
    NSRectAlignmentNone = 0,
    NSRectAlignmentTop,
    NSRectAlignmentTopLeading,
    NSRectAlignmentLeading,
    NSRectAlignmentBottomLeading,
    NSRectAlignmentBottom,
    NSRectAlignmentBottomTrailing,
    NSRectAlignmentTrailing,
    NSRectAlignmentTopTrailing,
} API_AVAILABLE(ios(13.0));

typedef NS_ENUM(NSInteger, UIContentInsetsReference) {
    UIContentInsetsReferenceAutomatic,
    UIContentInsetsReferenceNone,
    UIContentInsetsReferenceSafeArea,
    UIContentInsetsReferenceLayoutMargins,
    UIContentInsetsReferenceReadableContent,
} API_AVAILABLE(ios(14.0));

typedef NS_ENUM(NSInteger, UICollectionLayoutSectionOrthogonalScrollingBehavior) {
    UICollectionLayoutSectionOrthogonalScrollingBehaviorNone,
    UICollectionLayoutSectionOrthogonalScrollingBehaviorContinuous,
    UICollectionLayoutSectionOrthogonalScrollingBehaviorContinuousGroupLeadingBoundary,
    UICollectionLayoutSectionOrthogonalScrollingBehaviorPaging,
    UICollectionLayoutSectionOrthogonalScrollingBehaviorGroupPaging,
    UICollectionLayoutSectionOrthogonalScrollingBehaviorGroupPagingCentered,
} API_AVAILABLE(ios(13.0));

typedef NSCollectionLayoutSection * _Nullable (^UICollectionViewCompositionalLayoutSectionProvider)(NSInteger section, id<NSCollectionLayoutEnvironment> layoutEnvironment) API_AVAILABLE(ios(13.0));
typedef void (^NSCollectionLayoutSectionVisibleItemsInvalidationHandler)(NSArray<id<NSCollectionLayoutVisibleItem>> *visibleItems, CGPoint contentOffset, id<NSCollectionLayoutEnvironment> layoutEnvironment) API_AVAILABLE(ios(13.0));
typedef NSArray<NSCollectionLayoutGroupCustomItem *> * _Nonnull (^NSCollectionLayoutGroupCustomItemProvider)(id<NSCollectionLayoutEnvironment> layoutEnvironment) API_AVAILABLE(ios(13.0));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface UICollectionViewCompositionalLayoutConfiguration : NSObject <NSCopying>
@property (nonatomic) UIAxis scrollDirection;
@property (nonatomic) CGFloat interSectionSpacing;
@property (nonatomic, copy) NSArray<NSCollectionLayoutBoundarySupplementaryItem *> *boundarySupplementaryItems;
@property (nonatomic) UIContentInsetsReference contentInsetsReference API_AVAILABLE(ios(14.0));
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface UICollectionViewCompositionalLayout : UICollectionViewLayout
- (instancetype)initWithSection:(NSCollectionLayoutSection *)section;
- (instancetype)initWithSection:(NSCollectionLayoutSection *)section configuration:(UICollectionViewCompositionalLayoutConfiguration *)configuration;
- (instancetype)initWithSectionProvider:(UICollectionViewCompositionalLayoutSectionProvider)sectionProvider;
- (instancetype)initWithSectionProvider:(UICollectionViewCompositionalLayoutSectionProvider)sectionProvider configuration:(UICollectionViewCompositionalLayoutConfiguration *)configuration;
+ (instancetype)layoutWithListConfiguration:(UICollectionLayoutListConfiguration *)configuration NS_SWIFT_NAME(list(using:)) API_AVAILABLE(ios(14.0));
@property (nonatomic, copy) UICollectionViewCompositionalLayoutConfiguration *configuration;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutSection : NSObject <NSCopying>
+ (instancetype)sectionWithGroup:(NSCollectionLayoutGroup *)group;
+ (instancetype)sectionWithListConfiguration:(UICollectionLayoutListConfiguration *)configuration layoutEnvironment:(id<NSCollectionLayoutEnvironment>)layoutEnvironment NS_SWIFT_NAME(list(using:layoutEnvironment:)) API_AVAILABLE(ios(14.0));
@property (nonatomic) NSDirectionalEdgeInsets contentInsets;
@property (nonatomic) UIContentInsetsReference contentInsetsReference API_AVAILABLE(ios(14.0));
@property (nonatomic) UIContentInsetsReference supplementaryContentInsetsReference API_AVAILABLE(ios(16.0));
@property (nonatomic) CGFloat interGroupSpacing;
@property (nonatomic) UICollectionLayoutSectionOrthogonalScrollingBehavior orthogonalScrollingBehavior;
@property (nonatomic, copy) NSArray<NSCollectionLayoutBoundarySupplementaryItem *> *boundarySupplementaryItems;
@property (nonatomic) BOOL supplementariesFollowContentInsets API_DEPRECATED("Use supplementaryContentInsetsReference", ios(13.0, 16.0));
@property (nonatomic, copy, nullable) NSCollectionLayoutSectionVisibleItemsInvalidationHandler visibleItemsInvalidationHandler;
@property (nonatomic, copy) NSArray<NSCollectionLayoutDecorationItem *> *decorationItems;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutItem : NSObject <NSCopying>
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize;
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize supplementaryItems:(NSArray<NSCollectionLayoutSupplementaryItem *> *)supplementaryItems;
@property (nonatomic) NSDirectionalEdgeInsets contentInsets;
@property (nonatomic, copy, nullable) NSCollectionLayoutEdgeSpacing *edgeSpacing;
@property (nonatomic, readonly) NSCollectionLayoutSize *layoutSize;
@property (nonatomic, readonly) NSArray<NSCollectionLayoutSupplementaryItem *> *supplementaryItems;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutGroupCustomItem : NSObject <NSCopying>
+ (instancetype)customItemWithFrame:(CGRect)frame;
+ (instancetype)customItemWithFrame:(CGRect)frame zIndex:(NSInteger)zIndex;
@property (nonatomic, readonly) CGRect frame;
@property (nonatomic, readonly) NSInteger zIndex;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutGroup : NSCollectionLayoutItem <NSCopying>
+ (instancetype)horizontalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize subitem:(NSCollectionLayoutItem *)subitem count:(NSInteger)count NS_SWIFT_NAME(horizontal(layoutSize:subitem:count:)) API_DEPRECATED_WITH_REPLACEMENT("horizontalGroupWithLayoutSize:repeatingSubitem:count:", ios(13.0, 16.0));
+ (instancetype)horizontalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize repeatingSubitem:(NSCollectionLayoutItem *)subitem count:(NSInteger)count NS_SWIFT_NAME(horizontal(layoutSize:repeatingSubitem:count:)) API_AVAILABLE(ios(16.0));
+ (instancetype)horizontalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize subitems:(NSArray<NSCollectionLayoutItem *> *)subitems NS_SWIFT_NAME(horizontal(layoutSize:subitems:));
+ (instancetype)verticalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize subitem:(NSCollectionLayoutItem *)subitem count:(NSInteger)count NS_SWIFT_NAME(vertical(layoutSize:subitem:count:)) API_DEPRECATED_WITH_REPLACEMENT("verticalGroupWithLayoutSize:repeatingSubitem:count:", ios(13.0, 16.0));
+ (instancetype)verticalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize repeatingSubitem:(NSCollectionLayoutItem *)subitem count:(NSInteger)count NS_SWIFT_NAME(vertical(layoutSize:repeatingSubitem:count:)) API_AVAILABLE(ios(16.0));
+ (instancetype)verticalGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize subitems:(NSArray<NSCollectionLayoutItem *> *)subitems NS_SWIFT_NAME(vertical(layoutSize:subitems:));
+ (instancetype)customGroupWithLayoutSize:(NSCollectionLayoutSize *)layoutSize itemProvider:(NSCollectionLayoutGroupCustomItemProvider)itemProvider NS_SWIFT_NAME(custom(layoutSize:itemProvider:));
@property (nonatomic, copy) NSArray<NSCollectionLayoutSupplementaryItem *> *supplementaryItems;
@property (nonatomic, copy, nullable) NSCollectionLayoutSpacing *interItemSpacing;
@property (nonatomic, readonly) NSArray<NSCollectionLayoutItem *> *subitems;
- (NSString *)visualDescription;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutDimension : NSObject <NSCopying>
+ (instancetype)fractionalWidthDimension:(CGFloat)fractionalWidth NS_SWIFT_NAME(fractionalWidth(_:));
+ (instancetype)fractionalHeightDimension:(CGFloat)fractionalHeight NS_SWIFT_NAME(fractionalHeight(_:));
+ (instancetype)absoluteDimension:(CGFloat)absoluteDimension NS_SWIFT_NAME(absolute(_:));
+ (instancetype)estimatedDimension:(CGFloat)estimatedDimension NS_SWIFT_NAME(estimated(_:));
+ (instancetype)uniformAcrossSiblingsWithEstimate:(CGFloat)estimatedDimension NS_SWIFT_NAME(uniformAcrossSiblings(estimate:)) API_AVAILABLE(ios(17.0));
@property (nonatomic, readonly) BOOL isFractionalWidth;
@property (nonatomic, readonly) BOOL isFractionalHeight;
@property (nonatomic, readonly) BOOL isAbsolute;
@property (nonatomic, readonly) BOOL isEstimated;
@property (nonatomic, readonly) BOOL isUniformAcrossSiblings API_AVAILABLE(ios(17.0));
@property (nonatomic, readonly) CGFloat dimension;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutSize : NSObject <NSCopying>
+ (instancetype)sizeWithWidthDimension:(NSCollectionLayoutDimension *)width heightDimension:(NSCollectionLayoutDimension *)height;
@property (nonatomic, readonly) NSCollectionLayoutDimension *widthDimension;
@property (nonatomic, readonly) NSCollectionLayoutDimension *heightDimension;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutSpacing : NSObject <NSCopying>
+ (instancetype)flexibleSpacing:(CGFloat)flexibleSpacing NS_SWIFT_NAME(flexible(_:));
+ (instancetype)fixedSpacing:(CGFloat)fixedSpacing NS_SWIFT_NAME(fixed(_:));
@property (nonatomic, readonly) CGFloat spacing;
@property (nonatomic, readonly) BOOL isFlexibleSpacing;
@property (nonatomic, readonly) BOOL isFixedSpacing;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutEdgeSpacing : NSObject <NSCopying>
+ (instancetype)spacingForLeading:(nullable NSCollectionLayoutSpacing *)leading top:(nullable NSCollectionLayoutSpacing *)top trailing:(nullable NSCollectionLayoutSpacing *)trailing bottom:(nullable NSCollectionLayoutSpacing *)bottom NS_SWIFT_NAME(init(leading:top:trailing:bottom:));
@property (nonatomic, readonly, nullable) NSCollectionLayoutSpacing *leading;
@property (nonatomic, readonly, nullable) NSCollectionLayoutSpacing *top;
@property (nonatomic, readonly, nullable) NSCollectionLayoutSpacing *trailing;
@property (nonatomic, readonly, nullable) NSCollectionLayoutSpacing *bottom;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutSupplementaryItem : NSCollectionLayoutItem <NSCopying>
+ (instancetype)supplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind containerAnchor:(NSCollectionLayoutAnchor *)containerAnchor;
+ (instancetype)supplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind containerAnchor:(NSCollectionLayoutAnchor *)containerAnchor itemAnchor:(NSCollectionLayoutAnchor *)itemAnchor;
@property (nonatomic) NSInteger zIndex;
@property (nonatomic, readonly) NSString *elementKind;
@property (nonatomic, readonly) NSCollectionLayoutAnchor *containerAnchor;
@property (nonatomic, readonly, nullable) NSCollectionLayoutAnchor *itemAnchor;
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize NS_UNAVAILABLE;
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize supplementaryItems:(NSArray<NSCollectionLayoutSupplementaryItem *> *)supplementaryItems NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutBoundarySupplementaryItem : NSCollectionLayoutSupplementaryItem <NSCopying>
+ (instancetype)boundarySupplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind alignment:(NSRectAlignment)alignment;
+ (instancetype)boundarySupplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind alignment:(NSRectAlignment)alignment absoluteOffset:(CGPoint)absoluteOffset;
@property (nonatomic) BOOL extendsBoundary;
@property (nonatomic) BOOL pinToVisibleBounds;
@property (nonatomic, readonly) NSRectAlignment alignment;
@property (nonatomic, readonly) CGPoint offset;
+ (instancetype)supplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind containerAnchor:(NSCollectionLayoutAnchor *)containerAnchor NS_UNAVAILABLE;
+ (instancetype)supplementaryItemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize elementKind:(NSString *)elementKind containerAnchor:(NSCollectionLayoutAnchor *)containerAnchor itemAnchor:(NSCollectionLayoutAnchor *)itemAnchor NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutDecorationItem : NSCollectionLayoutItem <NSCopying>
+ (instancetype)backgroundDecorationItemWithElementKind:(NSString *)elementKind NS_SWIFT_NAME(background(elementKind:));
@property (nonatomic) NSInteger zIndex;
@property (nonatomic, readonly) NSString *elementKind;
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize NS_UNAVAILABLE;
+ (instancetype)itemWithLayoutSize:(NSCollectionLayoutSize *)layoutSize supplementaryItems:(NSArray<NSCollectionLayoutSupplementaryItem *> *)supplementaryItems NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface NSCollectionLayoutAnchor : NSObject <NSCopying>
+ (instancetype)layoutAnchorWithEdges:(NSDirectionalRectEdge)edges;
+ (instancetype)layoutAnchorWithEdges:(NSDirectionalRectEdge)edges absoluteOffset:(CGPoint)absoluteOffset NS_SWIFT_NAME(init(edges:absoluteOffset:));
+ (instancetype)layoutAnchorWithEdges:(NSDirectionalRectEdge)edges fractionalOffset:(CGPoint)fractionalOffset NS_SWIFT_NAME(init(edges:fractionalOffset:));
@property (nonatomic, readonly) NSDirectionalRectEdge edges;
@property (nonatomic, readonly) CGPoint offset;
@property (nonatomic, readonly) BOOL isAbsoluteOffset;
@property (nonatomic, readonly) BOOL isFractionalOffset;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@protocol NSCollectionLayoutContainer <NSObject>
@property (nonatomic, readonly) CGSize contentSize;
@property (nonatomic, readonly) CGSize effectiveContentSize;
@property (nonatomic, readonly) NSDirectionalEdgeInsets contentInsets;
@property (nonatomic, readonly) NSDirectionalEdgeInsets effectiveContentInsets;
@end

API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@protocol NSCollectionLayoutEnvironment <NSObject>
@property (nonatomic, readonly) id<NSCollectionLayoutContainer> container;
@property (nonatomic, readonly) UITraitCollection *traitCollection;
@end

API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@protocol NSCollectionLayoutVisibleItem <NSObject, UIDynamicItem>
@property (nonatomic) CGFloat alpha;
@property (nonatomic) NSInteger zIndex;
@property (nonatomic, getter=isHidden) BOOL hidden;
@property (nonatomic) CGPoint center;
@property (nonatomic) CGAffineTransform transform;
@property (nonatomic) CATransform3D transform3D;
@property (nonatomic, readonly) NSString *name;
@property (nonatomic, readonly) NSIndexPath *indexPath;
@property (nonatomic, readonly) CGRect frame;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readonly) UICollectionElementCategory representedElementCategory;
@property (nonatomic, readonly, nullable) NSString *representedElementKind;
@end

NS_ASSUME_NONNULL_END
