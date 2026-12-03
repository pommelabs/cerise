/* cerise: NSUbiquitousKeyValueStore, the iCloud key-value store. Declared
   from Apple's NSUbiquitousKeyValueStore class reference. */
#import <Foundation/NSObject.h>
#import <Foundation/NSNotification.h>
@class NSArray<ObjectType>, NSDictionary<KeyType, ObjectType>, NSData, NSString;
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(5.0))
@interface NSUbiquitousKeyValueStore : NSObject
@property (class, readonly, strong) NSUbiquitousKeyValueStore *defaultStore;
- (nullable id)objectForKey:(NSString *)aKey;
- (void)setObject:(nullable id)anObject forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)removeObjectForKey:(NSString *)aKey;
- (nullable NSString *)stringForKey:(NSString *)aKey;
- (nullable NSArray *)arrayForKey:(NSString *)aKey;
- (nullable NSDictionary<NSString *, id> *)dictionaryForKey:(NSString *)aKey;
- (nullable NSData *)dataForKey:(NSString *)aKey;
- (long long)longLongForKey:(NSString *)aKey;
- (double)doubleForKey:(NSString *)aKey;
- (BOOL)boolForKey:(NSString *)aKey;
- (void)setString:(nullable NSString *)aString forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setData:(nullable NSData *)aData forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setArray:(nullable NSArray *)anArray forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setDictionary:(nullable NSDictionary<NSString *, id> *)aDictionary forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setLongLong:(long long)value forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setDouble:(double)value forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
- (void)setBool:(BOOL)value forKey:(NSString *)aKey NS_SWIFT_NAME(set(_:forKey:));
@property (readonly, copy) NSDictionary<NSString *, id> *dictionaryRepresentation;
- (BOOL)synchronize;
@end
FOUNDATION_EXPORT NSNotificationName const NSUbiquitousKeyValueStoreDidChangeExternallyNotification API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSString * const NSUbiquitousKeyValueStoreChangeReasonKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSString * const NSUbiquitousKeyValueStoreChangedKeysKey API_AVAILABLE(ios(5.0));
NS_ENUM(NSInteger) {
    NSUbiquitousKeyValueStoreServerChange API_AVAILABLE(ios(5.0)),
    NSUbiquitousKeyValueStoreInitialSyncChange API_AVAILABLE(ios(5.0)),
    NSUbiquitousKeyValueStoreQuotaViolationChange API_AVAILABLE(ios(5.0)),
    NSUbiquitousKeyValueStoreAccountChange API_AVAILABLE(ios(6.0)),
};
NS_ASSUME_NONNULL_END
