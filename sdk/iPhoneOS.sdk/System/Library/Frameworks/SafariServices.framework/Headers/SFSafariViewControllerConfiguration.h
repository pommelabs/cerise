/* cerise: SFSafariViewControllerConfiguration, the options a Safari view
   controller starts with. */
#import <Foundation/Foundation.h>
#import <SafariServices/SFFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class UIEventAttribution;
NS_SWIFT_NAME(SFSafariViewController.Configuration)
API_AVAILABLE(ios(11.0))
@interface SFSafariViewControllerConfiguration : NSObject <NSCopying>
@property (nonatomic) BOOL entersReaderIfAvailable;
@property (nonatomic) BOOL barCollapsingEnabled;
@property (nonatomic, copy, nullable) UIEventAttribution *eventAttribution API_AVAILABLE(ios(15.2));
@end
NS_ASSUME_NONNULL_END
