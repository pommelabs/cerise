/* cerise: ABUnknownPersonViewController, which shows a person who isn't
 * in the address book, and its delegate.
 *
 * Written from Apple's public AddressBookUI documentation
 * (developer.apple.com/documentation/addressbookui/abunknownpersonviewcontroller).
 */
#import <UIKit/UIKit.h>
#import <AddressBook/AddressBook.h>
NS_ASSUME_NONNULL_BEGIN
@protocol ABUnknownPersonViewControllerDelegate;
API_DEPRECATED("Use [CNContactViewController viewControllerForUnknownContact:]", ios(3.0, 9.0))
@interface ABUnknownPersonViewController : UIViewController
@property (nonatomic, weak, nullable) id<ABUnknownPersonViewControllerDelegate> unknownPersonViewDelegate;
@property (nonatomic, readwrite, nullable) ABAddressBookRef addressBook;
@property (nonatomic, readwrite) ABRecordRef displayedPerson;
@property (nonatomic, copy, nullable) NSString *alternateName;
@property (nonatomic, copy, nullable) NSString *message;
@property (nonatomic) BOOL allowsActions;
@property (nonatomic) BOOL allowsAddingToAddressBook;
@end
API_DEPRECATED("Use CNContactViewControllerDelegate", ios(3.0, 9.0))
@protocol ABUnknownPersonViewControllerDelegate <NSObject>
- (void)unknownPersonViewController:(ABUnknownPersonViewController *)unknownCardViewController didResolveToPerson:(nullable ABRecordRef)person;
@optional
- (BOOL)unknownPersonViewController:(ABUnknownPersonViewController *)personViewController shouldPerformDefaultActionForPerson:(ABRecordRef)person property:(ABPropertyID)property identifier:(ABMultiValueIdentifier)identifier API_AVAILABLE(ios(4.0));
@end
NS_ASSUME_NONNULL_END
