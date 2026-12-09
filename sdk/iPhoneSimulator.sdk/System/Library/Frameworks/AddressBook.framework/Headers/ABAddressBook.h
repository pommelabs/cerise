/* cerise: ABAddressBook, the device's address book database.
 *
 * Written from Apple's public Address Book documentation
 * (developer.apple.com/documentation/addressbook/abaddressbookref).
 */
#import <AddressBook/ABRecord.h>
CF_ASSUME_NONNULL_BEGIN
typedef CFTypeRef ABAddressBookRef;
AB_EXTERN const CFStringRef ABAddressBookErrorDomain AB_DEPRECATED("use CNErrorDomain");
enum {
	kABOperationNotPermittedByStoreError = 0,
	kABOperationNotPermittedByUserError,
};
typedef CF_ENUM(CFIndex, ABAuthorizationStatus) {
	kABAuthorizationStatusNotDetermined = 0,
	kABAuthorizationStatusRestricted,
	kABAuthorizationStatusDenied,
	kABAuthorizationStatusAuthorized,
} __API_DEPRECATED("use CNAuthorizationStatus", ios(6.0, 9.0));
typedef void (^ABAddressBookRequestAccessCompletionHandler)(bool granted, CFErrorRef __nullable error);
typedef void (*ABExternalChangeCallback)(ABAddressBookRef addressBook, CFDictionaryRef __nullable info, void * __nullable context);
AB_EXTERN ABAuthorizationStatus ABAddressBookGetAuthorizationStatus(void) __API_DEPRECATED("use [CNContactStore authorizationStatusForEntityType:]", ios(6.0, 9.0));
AB_EXTERN ABAddressBookRef __nullable ABAddressBookCreateWithOptions(CFDictionaryRef __nullable options, CFErrorRef * __nullable error) __API_DEPRECATED("use [[CNContactStore alloc] init]", ios(6.0, 9.0));
AB_EXTERN ABAddressBookRef ABAddressBookCreate(void) __API_DEPRECATED("use ABAddressBookCreateWithOptions", ios(2.0, 6.0));
AB_EXTERN void ABAddressBookRequestAccessWithCompletion(ABAddressBookRef addressBook, ABAddressBookRequestAccessCompletionHandler completion) __API_DEPRECATED("use [CNContactStore requestAccessForEntityType:completionHandler:]", ios(6.0, 9.0));
AB_EXTERN bool ABAddressBookSave(ABAddressBookRef addressBook, CFErrorRef * __nullable error) AB_DEPRECATED("use [CNContactStore executeSaveRequest:error:]");
AB_EXTERN bool ABAddressBookHasUnsavedChanges(ABAddressBookRef addressBook) AB_DEPRECATED("use CNSaveRequest");
AB_EXTERN bool ABAddressBookAddRecord(ABAddressBookRef addressBook, ABRecordRef record, CFErrorRef * __nullable error) AB_DEPRECATED("use CNSaveRequest");
AB_EXTERN bool ABAddressBookRemoveRecord(ABAddressBookRef addressBook, ABRecordRef record, CFErrorRef * __nullable error) AB_DEPRECATED("use CNSaveRequest");
AB_EXTERN CFStringRef __nullable ABAddressBookCopyLocalizedLabel(CFStringRef label) AB_DEPRECATED("use [CNLabeledValue localizedStringForLabel:]");
AB_EXTERN void ABAddressBookRegisterExternalChangeCallback(ABAddressBookRef addressBook, ABExternalChangeCallback callback, void * __nullable context) AB_DEPRECATED("use CNContactStoreDidChangeNotification");
AB_EXTERN void ABAddressBookUnregisterExternalChangeCallback(ABAddressBookRef addressBook, ABExternalChangeCallback callback, void * __nullable context) AB_DEPRECATED("use CNContactStoreDidChangeNotification");
AB_EXTERN void ABAddressBookRevert(ABAddressBookRef addressBook) AB_DEPRECATED("refetch CN objects");
CF_ASSUME_NONNULL_END
