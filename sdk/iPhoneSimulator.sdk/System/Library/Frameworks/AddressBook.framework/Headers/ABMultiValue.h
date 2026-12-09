/* cerise: ABMultiValue, a person's labelled list of values such as phone
 * numbers.
 *
 * Written from Apple's public Address Book documentation
 * (developer.apple.com/documentation/addressbook/abmultivalueref).
 */
#import <AddressBook/ABRecord.h>
CF_ASSUME_NONNULL_BEGIN
typedef CFTypeRef ABMultiValueRef;
typedef CFTypeRef ABMutableMultiValueRef;
typedef int32_t ABMultiValueIdentifier;
#define kABMultiValueInvalidIdentifier -1
AB_EXTERN ABPropertyType ABMultiValueGetPropertyType(ABMultiValueRef multiValue) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN CFIndex ABMultiValueGetCount(ABMultiValueRef multiValue) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN CFTypeRef __nullable ABMultiValueCopyValueAtIndex(ABMultiValueRef multiValue, CFIndex index) AB_DEPRECATED("use CNLabeledValue.value");
AB_EXTERN CFArrayRef __nullable ABMultiValueCopyArrayOfAllValues(ABMultiValueRef multiValue) AB_DEPRECATED("use CNLabeledValue.value");
AB_EXTERN CFStringRef __nullable ABMultiValueCopyLabelAtIndex(ABMultiValueRef multiValue, CFIndex index) AB_DEPRECATED("use CNLabeledValue.label");
AB_EXTERN CFIndex ABMultiValueGetIndexForIdentifier(ABMultiValueRef multiValue, ABMultiValueIdentifier identifier) AB_DEPRECATED("use CNLabeledValue.identifier");
AB_EXTERN ABMultiValueIdentifier ABMultiValueGetIdentifierAtIndex(ABMultiValueRef multiValue, CFIndex index) AB_DEPRECATED("use CNLabeledValue.identifier");
AB_EXTERN CFIndex ABMultiValueGetFirstIndexOfValue(ABMultiValueRef multiValue, CFTypeRef value) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN ABMutableMultiValueRef __nullable ABMultiValueCreateMutable(ABPropertyType type) AB_DEPRECATED("use [CNLabeledValue labeledValueWithLabel:value:]");
AB_EXTERN ABMutableMultiValueRef __nullable ABMultiValueCreateMutableCopy(ABMultiValueRef __nullable multiValue) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN bool ABMultiValueAddValueAndLabel(ABMutableMultiValueRef multiValue, CFTypeRef value, CFStringRef __nullable label, ABMultiValueIdentifier * __nullable outIdentifier) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN bool ABMultiValueInsertValueAndLabelAtIndex(ABMutableMultiValueRef multiValue, CFTypeRef value, CFStringRef __nullable label, CFIndex index, ABMultiValueIdentifier * __nullable outIdentifier) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN bool ABMultiValueRemoveValueAndLabelAtIndex(ABMutableMultiValueRef multiValue, CFIndex index) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN bool ABMultiValueReplaceValueAtIndex(ABMutableMultiValueRef multiValue, CFTypeRef value, CFIndex index) AB_DEPRECATED("use CNLabeledValue");
AB_EXTERN bool ABMultiValueReplaceLabelAtIndex(ABMutableMultiValueRef multiValue, CFStringRef __nullable label, CFIndex index) AB_DEPRECATED("use CNLabeledValue");
CF_ASSUME_NONNULL_END
