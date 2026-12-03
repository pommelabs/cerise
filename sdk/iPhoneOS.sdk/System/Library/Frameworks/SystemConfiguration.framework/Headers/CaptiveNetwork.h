/* cerise: CaptiveNetwork, the Wi-Fi network information API. */
#ifndef _CAPTIVENETWORK_H
#define _CAPTIVENETWORK_H
#include <CoreFoundation/CoreFoundation.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
Boolean CNSetSupportedSSIDs(CFArrayRef ssidArray);
Boolean CNMarkPortalOnline(CFStringRef interfaceName);
Boolean CNMarkPortalOffline(CFStringRef interfaceName);
CFArrayRef __nullable CNCopySupportedInterfaces(void);
CFDictionaryRef __nullable CNCopyCurrentNetworkInfo(CFStringRef interfaceName);
extern const CFStringRef kCNNetworkInfoKeySSIDData;
extern const CFStringRef kCNNetworkInfoKeySSID;
extern const CFStringRef kCNNetworkInfoKeyBSSID;
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
