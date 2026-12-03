/* cerise: UIDataSourceTranslating, mapping index paths between a data
   source and what a table or collection view shows during updates. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
NS_SWIFT_UI_ACTOR
@protocol UIDataSourceTranslating <NSObject>
- (NSInteger)presentationSectionIndexForDataSourceSectionIndex:(NSInteger)dataSourceSection;
- (NSInteger)dataSourceSectionIndexForPresentationSectionIndex:(NSInteger)presentationSection;
- (nullable NSIndexPath *)presentationIndexPathForDataSourceIndexPath:(nullable NSIndexPath *)dataSourceIndexPath;
- (nullable NSIndexPath *)dataSourceIndexPathForPresentationIndexPath:(nullable NSIndexPath *)presentationIndexPath;
- (void)performUsingPresentationValues:(void (NS_NOESCAPE ^)(void))actionsToTranslate;
@end
NS_ASSUME_NONNULL_END
