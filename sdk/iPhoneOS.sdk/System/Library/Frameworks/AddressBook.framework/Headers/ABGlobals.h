/* cerise: the generic labels Address Book's multi-values use.
 *
 * Written from Apple's public Address Book documentation
 * (developer.apple.com/documentation/addressbook/generic_property_labels).
 */
#import <AddressBook/ABRecord.h>
CF_ASSUME_NONNULL_BEGIN
AB_EXTERN const CFStringRef kABWorkLabel AB_DEPRECATED("use CNLabelWork");
AB_EXTERN const CFStringRef kABHomeLabel AB_DEPRECATED("use CNLabelHome");
AB_EXTERN const CFStringRef kABOtherLabel AB_DEPRECATED("use CNLabelOther");
CF_ASSUME_NONNULL_END
