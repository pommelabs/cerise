/* cerise: formatting an address dictionary as text.
 *
 * Written from Apple's public AddressBookUI documentation
 * (developer.apple.com/documentation/addressbookui/1621863-abcreatestringwithaddressdictiona).
 */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
FOUNDATION_EXTERN NSString *ABCreateStringWithAddressDictionary(NSDictionary *address, BOOL addCountryName) API_DEPRECATED("Use CNPostalAddressFormatter", ios(4.0, 9.0));
NS_ASSUME_NONNULL_END
