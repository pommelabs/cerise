/* cerise: Core Data's error codes and the keys of their userInfo.
 *
 * Written from Apple's public documentation
 * (developer.apple.com/documentation/coredata/1535452-validation_error_codes
 * and the related error code pages).
 */
#import <CoreData/CoreDataDefines.h>
NS_ASSUME_NONNULL_BEGIN
COREDATA_EXTERN NSString * const NSDetailedErrorsKey;
COREDATA_EXTERN NSString * const NSValidationObjectErrorKey;
COREDATA_EXTERN NSString * const NSValidationKeyErrorKey;
COREDATA_EXTERN NSString * const NSValidationPredicateErrorKey;
COREDATA_EXTERN NSString * const NSValidationValueErrorKey;
COREDATA_EXTERN NSString * const NSAffectedStoresErrorKey;
COREDATA_EXTERN NSString * const NSAffectedObjectsErrorKey;
COREDATA_EXTERN NSString * const NSSQLiteErrorDomain;
enum : NSInteger {
	NSManagedObjectValidationError = 1550,
	NSValidationMultipleErrorsError = 1560,
	NSValidationMissingMandatoryPropertyError = 1570,
	NSValidationRelationshipLacksMinimumCountError = 1580,
	NSValidationRelationshipExceedsMaximumCountError = 1590,
	NSValidationRelationshipDeniedDeleteError = 1600,
	NSValidationNumberTooLargeError = 1610,
	NSValidationNumberTooSmallError = 1620,
	NSValidationDateTooLateError = 1630,
	NSValidationDateTooSoonError = 1640,
	NSValidationInvalidDateError = 1650,
	NSValidationStringTooLongError = 1660,
	NSValidationStringTooShortError = 1670,
	NSValidationStringPatternMatchingError = 1680,
	NSManagedObjectContextLockingError = 132000,
	NSPersistentStoreCoordinatorLockingError = 132010,
	NSManagedObjectReferentialIntegrityError = 133000,
	NSManagedObjectExternalRelationshipError = 133010,
	NSManagedObjectMergeError = 133020,
	NSPersistentStoreInvalidTypeError = 134000,
	NSPersistentStoreTypeMismatchError = 134010,
	NSPersistentStoreIncompatibleSchemaError = 134020,
	NSPersistentStoreSaveError = 134030,
	NSPersistentStoreIncompleteSaveError = 134040,
	NSCoreDataError = 134060,
	NSPersistentStoreOperationError = 134070,
	NSPersistentStoreOpenError = 134080,
	NSPersistentStoreTimeoutError = 134090,
	NSPersistentStoreIncompatibleVersionHashError = 134100,
	NSMigrationError = 134110,
	NSMigrationCancelledError = 134120,
	NSMigrationMissingSourceModelError = 134130,
	NSMigrationMissingMappingModelError = 134140,
	NSMigrationManagerSourceStoreError = 134150,
	NSMigrationManagerDestinationStoreError = 134160,
	NSEntityMigrationPolicyError = 134170,
	NSSQLiteError = 134180,
	NSInferredMappingModelError = 134190,
	NSExternalRecordImportError = 134200,
};
NS_ASSUME_NONNULL_END
