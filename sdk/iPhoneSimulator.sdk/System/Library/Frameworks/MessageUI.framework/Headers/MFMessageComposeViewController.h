/* cerise: MFMessageComposeViewController, the standard sheet for writing a
   text message. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, MessageComposeResult) {
    MessageComposeResultCancelled,
    MessageComposeResultSent,
    MessageComposeResultFailed,
};
extern NSString *const MFMessageComposeViewControllerAttachmentURL;
extern NSString *const MFMessageComposeViewControllerAttachmentAlternateFilename;
extern NSString *const MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification API_AVAILABLE(ios(5.0));
extern NSString *const MFMessageComposeViewControllerTextMessageAvailabilityKey API_AVAILABLE(ios(5.0));
@protocol MFMessageComposeViewControllerDelegate;
API_AVAILABLE(ios(4.0))
@interface MFMessageComposeViewController : UINavigationController
+ (BOOL)canSendText;
+ (BOOL)canSendSubject API_AVAILABLE(ios(7.0));
+ (BOOL)canSendAttachments API_AVAILABLE(ios(7.0));
+ (BOOL)isSupportedAttachmentUTI:(NSString *)uti API_AVAILABLE(ios(7.0));
@property (nonatomic, nullable, weak) id<MFMessageComposeViewControllerDelegate> messageComposeDelegate;
@property (nonatomic, nullable, copy) NSArray<NSString *> *recipients;
@property (nonatomic, nullable, copy) NSString *body;
@property (nonatomic, nullable, copy) NSString *subject API_AVAILABLE(ios(7.0));
@property (nonatomic, nullable, readonly, copy) NSArray<NSDictionary *> *attachments API_AVAILABLE(ios(7.0));
- (BOOL)addAttachmentURL:(NSURL *)attachmentURL withAlternateFilename:(nullable NSString *)alternateFilename API_AVAILABLE(ios(7.0));
- (BOOL)addAttachmentData:(NSData *)attachmentData typeIdentifier:(NSString *)uti filename:(NSString *)filename API_AVAILABLE(ios(7.0));
- (void)disableUserAttachments API_AVAILABLE(ios(7.0));
@end
@protocol MFMessageComposeViewControllerDelegate <NSObject>
@required
- (void)messageComposeViewController:(MFMessageComposeViewController *)controller didFinishWithResult:(MessageComposeResult)result;
@end
NS_ASSUME_NONNULL_END
