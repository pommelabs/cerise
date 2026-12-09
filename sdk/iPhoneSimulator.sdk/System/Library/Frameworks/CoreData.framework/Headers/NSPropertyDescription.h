/* cerise: NSPropertyDescription and its attribute, relationship and fetched
 * property subclasses, which describe an entity's properties.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata/nspropertydescription,
 * nsattributedescription, nsrelationshipdescription and
 * nsfetchedpropertydescription).
 */
#import <CoreData/CoreDataDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class NSEntityDescription;
@class NSFetchRequest;
@interface NSPropertyDescription : NSObject <NSCoding, NSCopying>
@property (nonatomic, readonly, unsafe_unretained) NSEntityDescription *entity;
@property (nonatomic, copy) NSString *name;
@property (getter=isOptional) BOOL optional;
@property (getter=isTransient) BOOL transient;
@property (readonly, strong) NSArray<NSPredicate *> *validationPredicates;
@property (readonly, strong) NSArray *validationWarnings;
- (void)setValidationPredicates:(nullable NSArray<NSPredicate *> *)validationPredicates withValidationWarnings:(nullable NSArray<NSString *> *)validationWarnings;
@property (nonatomic, strong, nullable) NSDictionary *userInfo;
@property (getter=isIndexed) BOOL indexed;
@property (readonly, copy) NSData *versionHash;
@property (nullable, copy) NSString *versionHashModifier;
@property (copy, nullable) NSString *renamingIdentifier;
@end
typedef NS_ENUM(NSUInteger, NSAttributeType) {
	NSUndefinedAttributeType = 0,
	NSInteger16AttributeType = 100,
	NSInteger32AttributeType = 200,
	NSInteger64AttributeType = 300,
	NSDecimalAttributeType = 400,
	NSDoubleAttributeType = 500,
	NSFloatAttributeType = 600,
	NSStringAttributeType = 700,
	NSBooleanAttributeType = 800,
	NSDateAttributeType = 900,
	NSBinaryDataAttributeType = 1000,
	NSTransformableAttributeType = 1800,
	NSObjectIDAttributeType = 2000,
};
@interface NSAttributeDescription : NSPropertyDescription
@property NSAttributeType attributeType;
@property (nullable, copy) NSString *attributeValueClassName;
@property (nullable, retain) id defaultValue;
@property (nullable, copy) NSString *valueTransformerName;
@end
typedef NS_ENUM(NSUInteger, NSDeleteRule) {
	NSNoActionDeleteRule,
	NSNullifyDeleteRule,
	NSCascadeDeleteRule,
	NSDenyDeleteRule,
};
@interface NSRelationshipDescription : NSPropertyDescription
@property (nullable, nonatomic, unsafe_unretained) NSEntityDescription *destinationEntity;
@property (nullable, nonatomic, unsafe_unretained) NSRelationshipDescription *inverseRelationship;
@property NSUInteger maxCount;
@property NSUInteger minCount;
@property NSDeleteRule deleteRule;
@property (getter=isToMany, readonly) BOOL toMany;
@end
@interface NSFetchedPropertyDescription : NSPropertyDescription
@property (nullable, strong) NSFetchRequest *fetchRequest;
@end
NS_ASSUME_NONNULL_END
