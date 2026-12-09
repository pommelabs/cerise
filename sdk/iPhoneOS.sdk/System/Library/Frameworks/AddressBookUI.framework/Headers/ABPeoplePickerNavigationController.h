/* cerise: ABPeoplePickerNavigationController, which lets the user pick a
 * person or one of their values, and its delegate.
 *
 * Written from Apple's public AddressBookUI documentation
 * (developer.apple.com/documentation/addressbookui/abpeoplepickernavigationcontroller).
 */
#import <UIKit/UIKit.h>
#import <AddressBook/AddressBook.h>
NS_ASSUME_NONNULL_BEGIN
@protocol ABPeoplePickerNavigationControllerDelegate;
API_DEPRECATED("Use CNContactPickerViewController", ios(2.0, 9.0))
@interface ABPeoplePickerNavigationController : UINavigationController
@property (nonatomic, weak, nullable) id<ABPeoplePickerNavigationControllerDelegate> peoplePickerDelegate;
@property (nonatomic, copy, nullable) NSArray<NSNumber *> *displayedProperties;
@property (nonatomic, readwrite, nullable) ABAddressBookRef addressBook API_DEPRECATED("", ios(2.0, 8.0));
@property (nonatomic, copy, nullable) NSPredicate *predicateForEnablingPerson API_AVAILABLE(ios(8.0));
@property (nonatomic, copy, nullable) NSPredicate *predicateForSelectionOfPerson API_AVAILABLE(ios(8.0));
@property (nonatomic, copy, nullable) NSPredicate *predicateForSelectionOfProperty API_AVAILABLE(ios(8.0));
@end
API_DEPRECATED("Use CNContactPickerDelegate", ios(2.0, 9.0))
@protocol ABPeoplePickerNavigationControllerDelegate <NSObject>
@optional
- (void)peoplePickerNavigationController:(ABPeoplePickerNavigationController *)peoplePicker didSelectPerson:(ABRecordRef)person API_AVAILABLE(ios(8.0));
- (void)peoplePickerNavigationController:(ABPeoplePickerNavigationController *)peoplePicker didSelectPerson:(ABRecordRef)person property:(ABPropertyID)property identifier:(ABMultiValueIdentifier)identifier API_AVAILABLE(ios(8.0));
- (void)peoplePickerNavigationControllerDidCancel:(ABPeoplePickerNavigationController *)peoplePicker;
- (BOOL)peoplePickerNavigationController:(ABPeoplePickerNavigationController *)peoplePicker shouldContinueAfterSelectingPerson:(ABRecordRef)person API_DEPRECATED("Use peoplePickerNavigationController:didSelectPerson:", ios(2.0, 8.0));
- (BOOL)peoplePickerNavigationController:(ABPeoplePickerNavigationController *)peoplePicker shouldContinueAfterSelectingPerson:(ABRecordRef)person property:(ABPropertyID)property identifier:(ABMultiValueIdentifier)identifier API_DEPRECATED("Use peoplePickerNavigationController:didSelectPerson:property:identifier:", ios(2.0, 8.0));
@end
NS_ASSUME_NONNULL_END
