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
extern NSString *const MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification;
extern NSString *const MFMessageComposeViewControllerTextMessageAvailabilityKey;
@protocol MFMessageComposeViewControllerDelegate;
@interface MFMessageComposeViewController : UINavigationController
+ (BOOL)canSendText;
+ (BOOL)canSendSubject;
+ (BOOL)canSendAttachments;
+ (BOOL)isSupportedAttachmentUTI:(NSString *)uti;
@property (nonatomic, nullable, weak) id<MFMessageComposeViewControllerDelegate> messageComposeDelegate;
@property (nonatomic, nullable, copy) NSArray<NSString *> *recipients;
@property (nonatomic, nullable, copy) NSString *body;
@property (nonatomic, nullable, copy) NSString *subject;
@property (nonatomic, nullable, readonly, copy) NSArray<NSDictionary *> *attachments;
- (BOOL)addAttachmentURL:(NSURL *)attachmentURL withAlternateFilename:(nullable NSString *)alternateFilename;
- (BOOL)addAttachmentData:(NSData *)attachmentData typeIdentifier:(NSString *)uti filename:(NSString *)filename;
- (void)disableUserAttachments;
@end
@protocol MFMessageComposeViewControllerDelegate <NSObject>
@required
- (void)messageComposeViewController:(MFMessageComposeViewController *)controller didFinishWithResult:(MessageComposeResult)result;
@end
NS_ASSUME_NONNULL_END
