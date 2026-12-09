/* cerise: ABNewPersonViewController, which creates a person, and its
 * delegate.
 *
 * Written from Apple's public AddressBookUI documentation
 * (developer.apple.com/documentation/addressbookui/abnewpersonviewcontroller).
 */
#import <UIKit/UIKit.h>
#import <AddressBook/AddressBook.h>
NS_ASSUME_NONNULL_BEGIN
@protocol ABNewPersonViewControllerDelegate;
API_DEPRECATED("Use [CNContactViewController viewControllerForNewContact:]", ios(2.0, 9.0))
@interface ABNewPersonViewController : UIViewController
@property (nonatomic, weak, nullable) id<ABNewPersonViewControllerDelegate> newPersonViewDelegate;
@property (nonatomic, readwrite, nullable) ABAddressBookRef addressBook;
@property (nonatomic, readwrite, nullable) ABRecordRef displayedPerson;
@property (nonatomic, readwrite, nullable) ABRecordRef parentGroup;
@end
API_DEPRECATED("Use CNContactViewControllerDelegate", ios(2.0, 9.0))
@protocol ABNewPersonViewControllerDelegate <NSObject>
- (void)newPersonViewController:(ABNewPersonViewController *)newPersonView didCompleteWithNewPerson:(nullable ABRecordRef)person;
@end
NS_ASSUME_NONNULL_END
