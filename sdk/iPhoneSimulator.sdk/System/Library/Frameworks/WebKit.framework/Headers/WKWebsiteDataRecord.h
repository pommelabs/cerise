/* cerise: WKWebsiteDataRecord, the data a site has stored, and the
   types of website data. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_EXTERN NSString * const WKWebsiteDataTypeFetchCache API_AVAILABLE(ios(11.3));
WK_EXTERN NSString * const WKWebsiteDataTypeDiskCache API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeMemoryCache API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeOfflineWebApplicationCache API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeCookies API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeSessionStorage API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeLocalStorage API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeWebSQLDatabases API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeIndexedDBDatabases API_AVAILABLE(ios(9.0));
WK_EXTERN NSString * const WKWebsiteDataTypeServiceWorkerRegistrations API_AVAILABLE(ios(11.3));
WK_EXTERN NSString * const WKWebsiteDataTypeFileSystem API_AVAILABLE(ios(16.0));
WK_EXTERN NSString * const WKWebsiteDataTypeSearchFieldRecentSearches API_AVAILABLE(ios(17.0));
WK_EXTERN NSString * const WKWebsiteDataTypeMediaKeys API_AVAILABLE(ios(17.0));
WK_EXTERN NSString * const WKWebsiteDataTypeHashSalt API_AVAILABLE(ios(17.0));
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(9.0))
@interface WKWebsiteDataRecord : NSObject
@property (nonatomic, readonly, copy) NSString *displayName;
@property (nonatomic, readonly, copy) NSSet<NSString *> *dataTypes;
@end
NS_ASSUME_NONNULL_END
