/* cerise: NSPersistentStoreCoordinator, which joins a managed object model
 * to its persistent stores, with the store types and options.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata/nspersistentstorecoordinator).
 */
#import <CoreData/CoreDataDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class NSManagedObjectModel;
@class NSManagedObjectID;
@class NSPersistentStore;
COREDATA_EXTERN NSString * const NSSQLiteStoreType;
COREDATA_EXTERN NSString * const NSBinaryStoreType;
COREDATA_EXTERN NSString * const NSInMemoryStoreType;
COREDATA_EXTERN NSString * const NSStoreTypeKey;
COREDATA_EXTERN NSString * const NSStoreUUIDKey;
COREDATA_EXTERN NSString * const NSPersistentStoreCoordinatorStoresDidChangeNotification;
COREDATA_EXTERN NSString * const NSAddedPersistentStoresKey;
COREDATA_EXTERN NSString * const NSRemovedPersistentStoresKey;
COREDATA_EXTERN NSString * const NSUUIDChangedPersistentStoresKey;
COREDATA_EXTERN NSString * const NSReadOnlyPersistentStoreOption;
COREDATA_EXTERN NSString * const NSPersistentStoreTimeoutOption;
COREDATA_EXTERN NSString * const NSSQLitePragmasOption;
COREDATA_EXTERN NSString * const NSSQLiteAnalyzeOption;
COREDATA_EXTERN NSString * const NSSQLiteManualVacuumOption;
COREDATA_EXTERN NSString * const NSIgnorePersistentStoreVersioningOption;
COREDATA_EXTERN NSString * const NSMigratePersistentStoresAutomaticallyOption;
COREDATA_EXTERN NSString * const NSInferMappingModelAutomaticallyOption;
COREDATA_EXTERN NSString * const NSStoreModelVersionHashesKey;
COREDATA_EXTERN NSString * const NSStoreModelVersionIdentifiersKey;
COREDATA_EXTERN NSString * const NSPersistentStoreOSCompatibility;
@interface NSPersistentStoreCoordinator : NSObject <NSLocking>
- (instancetype)initWithManagedObjectModel:(NSManagedObjectModel *)model NS_DESIGNATED_INITIALIZER;
@property (readonly, strong) NSManagedObjectModel *managedObjectModel;
@property (readonly, strong) NSArray<__kindof NSPersistentStore *> *persistentStores;
- (nullable __kindof NSPersistentStore *)persistentStoreForURL:(NSURL *)URL;
- (NSURL *)URLForPersistentStore:(NSPersistentStore *)store;
- (BOOL)setURL:(NSURL *)url forPersistentStore:(NSPersistentStore *)store;
- (nullable __kindof NSPersistentStore *)addPersistentStoreWithType:(NSString *)storeType configuration:(nullable NSString *)configuration URL:(nullable NSURL *)storeURL options:(nullable NSDictionary *)options error:(NSError **)error;
- (BOOL)removePersistentStore:(NSPersistentStore *)store error:(NSError **)error;
- (void)setMetadata:(nullable NSDictionary<NSString *, id> *)metadata forPersistentStore:(NSPersistentStore *)store;
- (NSDictionary<NSString *, id> *)metadataForPersistentStore:(NSPersistentStore *)store;
- (nullable NSManagedObjectID *)managedObjectIDForURIRepresentation:(NSURL *)url;
+ (nullable NSDictionary<NSString *, id> *)metadataForPersistentStoreOfType:(nullable NSString *)storeType URL:(NSURL *)url error:(NSError **)error;
+ (BOOL)setMetadata:(nullable NSDictionary<NSString *, id> *)metadata forPersistentStoreOfType:(nullable NSString *)storeType URL:(NSURL *)url error:(NSError **)error;
- (nullable NSPersistentStore *)migratePersistentStore:(NSPersistentStore *)store toURL:(NSURL *)URL options:(nullable NSDictionary *)options withType:(NSString *)storeType error:(NSError **)error;
- (void)lock;
- (void)unlock;
- (BOOL)tryLock;
@end
NS_ASSUME_NONNULL_END
