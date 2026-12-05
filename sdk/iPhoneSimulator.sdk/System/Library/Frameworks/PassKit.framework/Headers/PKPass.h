/* cerise: Wallet passes. PKObject, PKPass and PKPassLibrary. Written from
   Apple's public PassKit documentation. */
#import <Foundation/Foundation.h>
#import <PassKit/PKConstants.h>
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(6.0))
@interface PKObject : NSObject
@end

typedef NS_ENUM(NSUInteger, PKPassType) {
    PKPassTypeBarcode = 0,
    PKPassTypeSecureElement = 1,
    PKPassTypeAny = ~(NSUInteger)0,
} API_AVAILABLE(ios(8.0));

API_AVAILABLE(ios(6.0))
@interface PKPass : PKObject
- (nullable instancetype)initWithData:(NSData *)data error:(NSError *_Nullable *_Nullable)error;
@property (nonatomic, readonly) PKPassType passType API_AVAILABLE(ios(8.0));
@property (nonatomic, copy, readonly) NSString *serialNumber;
@property (nonatomic, copy, readonly) NSString *passTypeIdentifier;
@property (nonatomic, copy, readonly, nullable) NSURL *webServiceURL;
@property (nonatomic, copy, readonly, nullable) NSString *authenticationToken;
@property (nonatomic, copy, readonly) NSString *localizedName;
@property (nonatomic, copy, readonly) NSString *localizedDescription;
@property (nonatomic, copy, readonly) NSString *organizationName;
@property (nonatomic, copy, readonly, nullable) NSDate *relevantDate;
@property (nonatomic, copy, readonly, nullable) NSDictionary *userInfo API_AVAILABLE(ios(7.0));
@property (nonatomic, copy, readonly, nullable) NSURL *passURL;
@property (nonatomic, assign, readonly, getter=isRemotePass) BOOL remotePass API_AVAILABLE(ios(9.0));
@property (nonatomic, copy, readonly) NSString *deviceName API_AVAILABLE(ios(9.0));
- (nullable id)localizedValueForFieldKey:(NSString *)key;
@end

typedef NS_ENUM(NSInteger, PKPassLibraryAddPassesStatus) {
    PKPassLibraryDidAddPasses = 0,
    PKPassLibraryShouldReviewPasses = 1,
    PKPassLibraryDidCancelAddPasses = 2,
} API_AVAILABLE(ios(7.0));

API_AVAILABLE(ios(6.0))
@interface PKPassLibrary : NSObject
+ (BOOL)isPassLibraryAvailable;
- (NSArray<PKPass *> *)passes;
- (NSArray<PKPass *> *)passesOfType:(PKPassType)passType API_AVAILABLE(ios(8.0));
- (BOOL)containsPass:(PKPass *)pass;
- (nullable PKPass *)passWithPassTypeIdentifier:(NSString *)identifier serialNumber:(NSString *)serialNumber;
- (void)removePass:(PKPass *)pass;
- (BOOL)replacePassWithPass:(PKPass *)pass;
- (void)addPasses:(NSArray<PKPass *> *)passes withCompletionHandler:(nullable void (^)(PKPassLibraryAddPassesStatus status))completion API_AVAILABLE(ios(7.0));
@end

NS_ASSUME_NONNULL_END
