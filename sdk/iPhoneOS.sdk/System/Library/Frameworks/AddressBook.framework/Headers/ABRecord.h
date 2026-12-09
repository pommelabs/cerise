/* cerise: ABRecord, the base of Address Book's people and groups.
 *
 * Written from Apple's public Address Book documentation
 * (developer.apple.com/documentation/addressbook/abrecordref).
 */
#import <CoreFoundation/CoreFoundation.h>
#import <Availability.h>
#ifndef AB_EXTERN
#ifdef __cplusplus
#define AB_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define AB_EXTERN extern __attribute__((visibility("default")))
#endif
#endif
#define AB_DEPRECATED(msg) __API_DEPRECATED(msg, ios(2.0, 9.0))
CF_ASSUME_NONNULL_BEGIN
typedef CFTypeRef ABRecordRef;
typedef int32_t ABRecordID;
typedef int32_t ABPropertyID;
typedef uint32_t ABRecordType;
enum {
	kABPersonType = 0,
	kABGroupType = 1,
	kABSourceType = 2,
};
#define kABMultiValueMask (1 << 8)
typedef uint32_t ABPropertyType;
enum {
	kABInvalidPropertyType = 0x0,
	kABStringPropertyType = 0x1,
	kABIntegerPropertyType = 0x2,
	kABRealPropertyType = 0x3,
	kABDateTimePropertyType = 0x4,
	kABDictionaryPropertyType = 0x5,
	kABMultiStringPropertyType = kABMultiValueMask | kABStringPropertyType,
	kABMultiIntegerPropertyType = kABMultiValueMask | kABIntegerPropertyType,
	kABMultiRealPropertyType = kABMultiValueMask | kABRealPropertyType,
	kABMultiDateTimePropertyType = kABMultiValueMask | kABDateTimePropertyType,
	kABMultiDictionaryPropertyType = kABMultiValueMask | kABDictionaryPropertyType,
};
#define kABRecordInvalidID -1
#define kABPropertyInvalidID -1
AB_EXTERN ABRecordID ABRecordGetRecordID(ABRecordRef record) AB_DEPRECATED("use CNContact.identifier");
AB_EXTERN ABRecordType ABRecordGetRecordType(ABRecordRef record) AB_DEPRECATED("use CNContact");
AB_EXTERN CFTypeRef __nullable ABRecordCopyValue(ABRecordRef record, ABPropertyID property) AB_DEPRECATED("use CNContact properties");
AB_EXTERN bool ABRecordSetValue(ABRecordRef record, ABPropertyID property, CFTypeRef value, CFErrorRef * __nullable error) AB_DEPRECATED("use CNMutableContact properties");
AB_EXTERN bool ABRecordRemoveValue(ABRecordRef record, ABPropertyID property, CFErrorRef * __nullable error) AB_DEPRECATED("use CNMutableContact properties");
AB_EXTERN CFStringRef __nullable ABRecordCopyCompositeName(ABRecordRef record) AB_DEPRECATED("use CNContactFormatter");
CF_ASSUME_NONNULL_END
