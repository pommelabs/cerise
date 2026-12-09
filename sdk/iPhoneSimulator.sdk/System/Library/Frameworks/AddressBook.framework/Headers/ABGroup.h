/* cerise: ABGroup, a group of people records.
 *
 * Written from Apple's public Address Book documentation
 * (developer.apple.com/documentation/addressbook/abgroupref).
 */
#import <AddressBook/ABPerson.h>
CF_ASSUME_NONNULL_BEGIN
AB_EXTERN const ABPropertyID kABGroupNameProperty AB_DEPRECATED("use CNGroup.name");
AB_EXTERN ABRecordRef ABGroupCreate(void) AB_DEPRECATED("use [[CNMutableGroup alloc] init]");
AB_EXTERN CFArrayRef __nullable ABGroupCopyArrayOfAllMembers(ABRecordRef group) AB_DEPRECATED("use [CNContact predicateForContactsInGroupWithIdentifier:]");
AB_EXTERN CFArrayRef __nullable ABGroupCopyArrayOfAllMembersWithSortOrdering(ABRecordRef group, ABPersonSortOrdering sortOrdering) AB_DEPRECATED("use [CNContact predicateForContactsInGroupWithIdentifier:]");
AB_EXTERN bool ABGroupAddMember(ABRecordRef group, ABRecordRef person, CFErrorRef * __nullable error) AB_DEPRECATED("use [CNSaveRequest addMember:toGroup:]");
AB_EXTERN bool ABGroupRemoveMember(ABRecordRef group, ABRecordRef member, CFErrorRef * __nullable error) AB_DEPRECATED("use [CNSaveRequest removeMember:fromGroup:]");
AB_EXTERN ABRecordRef __nullable ABAddressBookGetGroupWithRecordID(ABAddressBookRef addressBook, ABRecordID recordID) AB_DEPRECATED("use [CNGroup predicateForGroupsWithIdentifiers:]");
AB_EXTERN CFIndex ABAddressBookGetGroupCount(ABAddressBookRef addressBook) AB_DEPRECATED("use [CNContactStore groupsMatchingPredicate:error:]");
AB_EXTERN CFArrayRef __nullable ABAddressBookCopyArrayOfAllGroups(ABAddressBookRef addressBook) AB_DEPRECATED("use [CNContactStore groupsMatchingPredicate:error:]");
CF_ASSUME_NONNULL_END
