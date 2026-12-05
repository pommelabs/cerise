/* cerise: NSURLProtectionSpace. */
#import <Foundation/NSObject.h>
#import <Security/SecBase.h>
@class NSString, NSArray<ObjectType>, NSData;
NS_ASSUME_NONNULL_BEGIN
FOUNDATION_EXPORT NSString * const NSURLProtectionSpaceHTTP;
FOUNDATION_EXPORT NSString * const NSURLProtectionSpaceHTTPS;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodDefault;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodHTTPBasic;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodHTTPDigest;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodClientCertificate;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodServerTrust;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodHTMLForm;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodNTLM;
FOUNDATION_EXPORT NSString * const NSURLAuthenticationMethodNegotiate;
@interface NSURLProtectionSpace : NSObject <NSSecureCoding, NSCopying>
- (instancetype)initWithHost:(NSString *)host port:(NSInteger)port protocol:(nullable NSString *)protocol realm:(nullable NSString *)realm authenticationMethod:(nullable NSString *)authenticationMethod;
@property (nullable, readonly, copy) NSString *realm;
@property (readonly) BOOL receivesCredentialSecurely;
@property (readonly) BOOL isProxy;
@property (readonly, copy) NSString *host;
@property (readonly) NSInteger port;
@property (nullable, readonly, copy) NSString *proxyType;
@property (nullable, readonly, copy) NSString *protocol;
@property (readonly, copy) NSString *authenticationMethod;
@property (nullable, readonly, copy) NSArray<NSData *> *distinguishedNames;
@property (nullable, readonly) SecTrustRef serverTrust;
@end
NS_ASSUME_NONNULL_END
