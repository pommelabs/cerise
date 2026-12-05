/* cerise: UICollectionViewListCell, a collection view cell with list
   styling: content and background configurations, indentation and
   accessories (Apple's UICollectionViewListCell documentation). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UICollectionViewCell.h>

NS_ASSUME_NONNULL_BEGIN

@class UIListContentConfiguration, UILayoutGuide;

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UICollectionViewListCell : UICollectionViewCell
- (UIListContentConfiguration *)defaultContentConfiguration;
@property (nonatomic) NSInteger indentationLevel;
@property (nonatomic) CGFloat indentationWidth;
@property (nonatomic) BOOL indentsAccessories;
/* The accessories, as UICellAccessory values in Swift. */
@property (nonatomic, copy) NSArray *accessories NS_REFINED_FOR_SWIFT;
@property (nonatomic, readonly) UILayoutGuide *separatorLayoutGuide;
@end

NS_ASSUME_NONNULL_END
