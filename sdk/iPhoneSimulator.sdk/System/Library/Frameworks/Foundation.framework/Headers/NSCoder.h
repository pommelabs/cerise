/* cerise: NSCoder. */
#import <Foundation/NSObject.h>
@class NSString, NSData, NSError;
@class NSSet<ObjectType>;
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, NSDecodingFailurePolicy) {
    NSDecodingFailurePolicyRaiseException = 0,
    NSDecodingFailurePolicySetErrorAndReturn = 1,
};

@interface NSCoder : NSObject
- (void)encodeValueOfObjCType:(const char *)type at:(const void *)addr;
- (void)encodeDataObject:(NSData *)data;
- (nullable NSData *)decodeDataObject;
- (void)decodeValueOfObjCType:(const char *)type at:(void *)data size:(NSUInteger)size API_AVAILABLE(ios(11.0));
- (NSInteger)versionForClassName:(NSString *)className;

- (void)encodeObject:(nullable id)object;
- (nullable id)decodeObject;
- (void)encodeRootObject:(id)rootObject;
- (void)encodeBycopyObject:(nullable id)anObject;
- (void)encodeByrefObject:(nullable id)anObject;
- (void)encodeConditionalObject:(nullable id)object;
- (void)encodeBytes:(nullable const void *)byteaddr length:(NSUInteger)length;
- (nullable void *)decodeBytesWithReturnedLength:(NSUInteger *)lengthp NS_RETURNS_INNER_POINTER;

@property (readonly) BOOL allowsKeyedCoding;
- (void)encodeObject:(nullable id)object forKey:(NSString *)key;
- (void)encodeConditionalObject:(nullable id)object forKey:(NSString *)key;
- (void)encodeBool:(BOOL)value forKey:(NSString *)key;
- (void)encodeInt:(int)value forKey:(NSString *)key;
- (void)encodeInt32:(int32_t)value forKey:(NSString *)key;
- (void)encodeInt64:(int64_t)value forKey:(NSString *)key;
- (void)encodeFloat:(float)value forKey:(NSString *)key;
- (void)encodeDouble:(double)value forKey:(NSString *)key;
- (void)encodeInteger:(NSInteger)value forKey:(NSString *)key;
- (void)encodeBytes:(nullable const uint8_t *)bytes length:(NSUInteger)length forKey:(NSString *)key;
- (BOOL)containsValueForKey:(NSString *)key;
- (nullable id)decodeObjectForKey:(NSString *)key;
- (nullable id)decodeTopLevelObjectForKey:(NSString *)key error:(NSError **)error API_AVAILABLE(ios(9.0));
- (BOOL)decodeBoolForKey:(NSString *)key;
- (int)decodeIntForKey:(NSString *)key;
- (int32_t)decodeInt32ForKey:(NSString *)key;
- (int64_t)decodeInt64ForKey:(NSString *)key;
- (float)decodeFloatForKey:(NSString *)key;
- (double)decodeDoubleForKey:(NSString *)key;
- (NSInteger)decodeIntegerForKey:(NSString *)key;
- (nullable const uint8_t *)decodeBytesForKey:(NSString *)key returnedLength:(nullable NSUInteger *)lengthp NS_RETURNS_INNER_POINTER;

@property (readonly) BOOL requiresSecureCoding API_AVAILABLE(ios(6.0));
- (nullable id)decodeObjectOfClass:(Class)aClass forKey:(NSString *)key NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(6.0));
- (nullable id)decodeObjectOfClasses:(nullable NSSet<Class> *)classes forKey:(NSString *)key NS_SWIFT_NAME(decodeObject(ofClasses:forKey:)) NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(6.0));
@property (nullable, readonly, copy) NSSet<Class> *allowedClasses API_AVAILABLE(ios(6.0));
- (void)failWithError:(NSError *)error API_AVAILABLE(ios(9.0));
@property (nullable, readonly, copy) NSError *error API_AVAILABLE(ios(9.0));
@property (readonly) NSDecodingFailurePolicy decodingFailurePolicy API_AVAILABLE(ios(9.0));
@end

NS_ASSUME_NONNULL_END
