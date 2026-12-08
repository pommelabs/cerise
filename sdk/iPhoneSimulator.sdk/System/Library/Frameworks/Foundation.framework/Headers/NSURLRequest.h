/* cerise: NSURLRequest. */
#import <Foundation/NSObject.h>
#import <Foundation/NSDate.h>
@class NSData, NSDictionary<KeyType, ObjectType>, NSInputStream, NSString, NSURL;
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, NSURLRequestCachePolicy) {
    NSURLRequestUseProtocolCachePolicy = 0,
    NSURLRequestReloadIgnoringLocalCacheData = 1,
    NSURLRequestReloadIgnoringLocalAndRemoteCacheData = 4,
    NSURLRequestReturnCacheDataElseLoad = 2,
    NSURLRequestReturnCacheDataDontLoad = 3,
    NSURLRequestReloadRevalidatingCacheData = 5,
    NSURLRequestReloadIgnoringCacheData = NSURLRequestReloadIgnoringLocalCacheData
};
typedef NS_ENUM(NSUInteger, NSURLRequestNetworkServiceType) {
    NSURLNetworkServiceTypeDefault = 0,
    NSURLNetworkServiceTypeVoIP = 1,
    NSURLNetworkServiceTypeVideo = 2,
    NSURLNetworkServiceTypeBackground = 3,
    NSURLNetworkServiceTypeVoice = 4,
    NSURLNetworkServiceTypeResponsiveData = 6,
    NSURLNetworkServiceTypeAVStreaming = 8,
    NSURLNetworkServiceTypeResponsiveAV = 9,
    NSURLNetworkServiceTypeCallSignaling = 11,
};
typedef NS_ENUM(NSUInteger, NSURLRequestAttribution) {
    NSURLRequestAttributionDeveloper = 0,
    NSURLRequestAttributionUser = 1,
};
NS_SWIFT_SENDABLE
@interface NSURLRequest : NSObject <NSSecureCoding, NSCopying, NSMutableCopying>
+ (instancetype)requestWithURL:(NSURL *)URL;
@property (class, readonly) BOOL supportsSecureCoding;
+ (instancetype)requestWithURL:(NSURL *)URL cachePolicy:(NSURLRequestCachePolicy)cachePolicy timeoutInterval:(NSTimeInterval)timeoutInterval;
- (instancetype)initWithURL:(NSURL *)URL;
- (instancetype)initWithURL:(NSURL *)URL cachePolicy:(NSURLRequestCachePolicy)cachePolicy timeoutInterval:(NSTimeInterval)timeoutInterval NS_DESIGNATED_INITIALIZER;
@property (nullable, readonly, copy) NSURL *URL;
@property (readonly) NSURLRequestCachePolicy cachePolicy;
@property (readonly) NSTimeInterval timeoutInterval;
@property (nullable, readonly, copy) NSURL *mainDocumentURL;
@property (readonly) NSURLRequestNetworkServiceType networkServiceType API_AVAILABLE(ios(4.0));
@property (readonly) BOOL allowsCellularAccess API_AVAILABLE(ios(6.0));
@property (readonly) BOOL allowsExpensiveNetworkAccess API_AVAILABLE(ios(13.0));
@property (readonly) BOOL allowsConstrainedNetworkAccess API_AVAILABLE(ios(13.0));
@property (readonly) BOOL assumesHTTP3Capable API_AVAILABLE(ios(14.5));
@property (readonly) NSURLRequestAttribution attribution API_AVAILABLE(ios(15.0));
@property (readonly) BOOL requiresDNSSECValidation API_AVAILABLE(ios(16.1));
@end
@interface NSMutableURLRequest : NSURLRequest
@property (nullable, copy) NSURL *URL;
@property NSURLRequestCachePolicy cachePolicy;
@property NSTimeInterval timeoutInterval;
@property (nullable, copy) NSURL *mainDocumentURL;
@property NSURLRequestNetworkServiceType networkServiceType API_AVAILABLE(ios(4.0));
@property BOOL allowsCellularAccess API_AVAILABLE(ios(6.0));
@property BOOL allowsExpensiveNetworkAccess API_AVAILABLE(ios(13.0));
@property BOOL allowsConstrainedNetworkAccess API_AVAILABLE(ios(13.0));
@property BOOL assumesHTTP3Capable API_AVAILABLE(ios(14.5));
@property NSURLRequestAttribution attribution API_AVAILABLE(ios(15.0));
@property BOOL requiresDNSSECValidation API_AVAILABLE(ios(16.1));
@end
@interface NSURLRequest (NSHTTPURLRequest)
@property (nullable, readonly, copy) NSString *HTTPMethod;
@property (nullable, readonly, copy) NSDictionary<NSString *, NSString *> *allHTTPHeaderFields;
- (nullable NSString *)valueForHTTPHeaderField:(NSString *)field;
@property (nullable, readonly, copy) NSData *HTTPBody;
@property (nullable, readonly, retain) NSInputStream *HTTPBodyStream;
@property (readonly) BOOL HTTPShouldHandleCookies;
@property (readonly) BOOL HTTPShouldUsePipelining API_AVAILABLE(ios(4.0));
@end
@interface NSMutableURLRequest (NSMutableHTTPURLRequest)
@property (copy) NSString *HTTPMethod;
@property (nullable, copy) NSDictionary<NSString *, NSString *> *allHTTPHeaderFields;
- (void)setValue:(nullable NSString *)value forHTTPHeaderField:(NSString *)field;
- (void)addValue:(NSString *)value forHTTPHeaderField:(NSString *)field;
@property (nullable, copy) NSData *HTTPBody;
@property (nullable, retain) NSInputStream *HTTPBodyStream;
@property BOOL HTTPShouldHandleCookies;
@property BOOL HTTPShouldUsePipelining API_AVAILABLE(ios(4.0));
@end
NS_ASSUME_NONNULL_END
