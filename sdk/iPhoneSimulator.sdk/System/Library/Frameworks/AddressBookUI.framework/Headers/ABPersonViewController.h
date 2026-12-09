/* cerise: ABPersonViewController, which shows (and can edit) one person,
 * and its delegate.
 *
 * Written from Apple's public AddressBookUI documentation
 * (developer.apple.com/documentation/addressbookui/abpersonviewcontroller).
 */
#import <UIKit/UIKit.h>
#import <AddressBook/AddressBook.h>
NS_ASSUME_NONNULL_BEGIN
@protocol ABPersonViewControllerDelegate;
API_DEPRECATED("Use CNContactViewController", ios(2.0, 9.0))
@interface ABPersonViewController : UIViewController <UIViewControllerRestoration>
@property (nonatomic, weak, nullable) id<ABPersonViewControllerDelegate> personViewDelegate;
@property (nonatomic, readwrite, nullable) ABAddressBookRef addressBook;
@property (nonatomic, readwrite) ABRecordRef displayedPerson;
@property (nonatomic, copy, nullable) NSArray<NSNumber *> *displayedProperties;
@property (nonatomic) BOOL allowsEditing;
@property (nonatomic) BOOL allowsActions API_AVAILABLE(ios(4.0));
@property (nonatomic) BOOL shouldShowLinkedPeople API_AVAILABLE(ios(4.0));
- (void)setHighlightedItemForProperty:(ABPropertyID)property withIdentifier:(ABMultiValueIdentifier)identifier;
@end
API_DEPRECATED("Use CNContactViewControllerDelegate", ios(2.0, 9.0))
@protocol ABPersonViewControllerDelegate <NSObject>
- (BOOL)personViewController:(ABPersonViewController *)personViewController shouldPerformDefaultActionForPerson:(ABRecordRef)person property:(ABPropertyID)property identifier:(ABMultiValueIdentifier)identifier;
@end
NS_ASSUME_NONNULL_END
