/* cerise: CaptiveNetwork, the Wi-Fi network information API. */
#ifndef _CAPTIVENETWORK_H
#define _CAPTIVENETWORK_H
#include <CoreFoundation/CoreFoundation.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
Boolean CNSetSupportedSSIDs(CFArrayRef ssidArray) API_AVAILABLE(ios(4.0));
Boolean CNMarkPortalOnline(CFStringRef interfaceName) API_AVAILABLE(ios(4.0));
Boolean CNMarkPortalOffline(CFStringRef interfaceName) API_AVAILABLE(ios(4.0));
CFArrayRef __nullable CNCopySupportedInterfaces(void) API_AVAILABLE(ios(4.1));
CFDictionaryRef __nullable CNCopyCurrentNetworkInfo(CFStringRef interfaceName) API_AVAILABLE(ios(4.1));
extern const CFStringRef kCNNetworkInfoKeySSIDData API_AVAILABLE(ios(4.1));
extern const CFStringRef kCNNetworkInfoKeySSID API_AVAILABLE(ios(4.1));
extern const CFStringRef kCNNetworkInfoKeyBSSID API_AVAILABLE(ios(4.1));
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
