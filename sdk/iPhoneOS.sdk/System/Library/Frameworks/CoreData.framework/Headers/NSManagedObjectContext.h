/* cerise: NSManagedObjectContext, the scratch pad of managed objects,
 * its change notifications and merge policies.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata/nsmanagedobjectcontext).
 */
#import <CoreData/CoreDataDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class NSManagedObject;
@class NSManagedObjectID;
@class NSFetchRequest;
@class NSPersistentStore;
@class NSPersistentStoreCoordinator;
COREDATA_EXTERN NSString * const NSManagedObjectContextWillSaveNotification API_AVAILABLE(ios(3.0));
COREDATA_EXTERN NSString * const NSManagedObjectContextDidSaveNotification;
COREDATA_EXTERN NSString * const NSManagedObjectContextObjectsDidChangeNotification;
COREDATA_EXTERN NSString * const NSInsertedObjectsKey;
COREDATA_EXTERN NSString * const NSUpdatedObjectsKey;
COREDATA_EXTERN NSString * const NSDeletedObjectsKey;
COREDATA_EXTERN NSString * const NSRefreshedObjectsKey;
COREDATA_EXTERN NSString * const NSInvalidatedObjectsKey;
COREDATA_EXTERN NSString * const NSInvalidatedAllObjectsKey;
COREDATA_EXTERN id NSErrorMergePolicy;
COREDATA_EXTERN id NSMergeByPropertyStoreTrumpMergePolicy;
COREDATA_EXTERN id NSMergeByPropertyObjectTrumpMergePolicy;
COREDATA_EXTERN id NSOverwriteMergePolicy;
COREDATA_EXTERN id NSRollbackMergePolicy;
typedef NS_ENUM(NSUInteger, NSManagedObjectContextConcurrencyType) {
	NSConfinementConcurrencyType = 0x00,
	NSPrivateQueueConcurrencyType = 0x01,
	NSMainQueueConcurrencyType = 0x02,
} API_AVAILABLE(ios(5.0));
@interface NSManagedObjectContext : NSObject <NSCoding, NSLocking>
- (instancetype)init;
- (instancetype)initWithConcurrencyType:(NSManagedObjectContextConcurrencyType)ct NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(5.0));
- (void)performBlock:(void (^)(void))block API_AVAILABLE(ios(5.0));
- (void)performBlockAndWait:(void (NS_NOESCAPE ^)(void))block API_AVAILABLE(ios(5.0));
@property (nullable, strong) NSPersistentStoreCoordinator *persistentStoreCoordinator;
@property (nullable, strong) NSManagedObjectContext *parentContext API_AVAILABLE(ios(5.0));
@property (readonly) NSManagedObjectContextConcurrencyType concurrencyType API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) NSUndoManager *undoManager;
@property (nonatomic, readonly) BOOL hasChanges;
@property (nonatomic, readonly, strong) NSMutableDictionary *userInfo API_AVAILABLE(ios(5.0));
- (nullable __kindof NSManagedObject *)objectRegisteredForID:(NSManagedObjectID *)objectID;
- (__kindof NSManagedObject *)objectWithID:(NSManagedObjectID *)objectID;
- (nullable __kindof NSManagedObject *)existingObjectWithID:(NSManagedObjectID *)objectID error:(NSError **)error API_AVAILABLE(ios(3.0));
- (nullable NSArray *)executeFetchRequest:(NSFetchRequest *)request error:(NSError **)error;
- (NSUInteger)countForFetchRequest:(NSFetchRequest *)request error:(NSError **)error;
- (void)insertObject:(NSManagedObject *)object;
- (void)deleteObject:(NSManagedObject *)object;
- (void)refreshObject:(NSManagedObject *)object mergeChanges:(BOOL)flag;
- (void)detectConflictsForObject:(NSManagedObject *)object;
- (void)observeValueForKeyPath:(nullable NSString *)keyPath ofObject:(nullable id)object change:(nullable NSDictionary<NSKeyValueChangeKey, id> *)change context:(nullable void *)context;
- (void)processPendingChanges;
- (void)assignObject:(id)object toPersistentStore:(NSPersistentStore *)store;
@property (nonatomic, readonly, strong) NSSet<__kindof NSManagedObject *> *insertedObjects;
@property (nonatomic, readonly, strong) NSSet<__kindof NSManagedObject *> *updatedObjects;
@property (nonatomic, readonly, strong) NSSet<__kindof NSManagedObject *> *deletedObjects;
@property (nonatomic, readonly, strong) NSSet<__kindof NSManagedObject *> *registeredObjects;
- (void)undo;
- (void)redo;
- (void)reset;
- (void)rollback;
- (BOOL)save:(NSError **)error;
- (void)lock;
- (void)unlock;
- (BOOL)tryLock;
@property BOOL propagatesDeletesAtEndOfEvent;
@property BOOL retainsRegisteredObjects;
@property NSTimeInterval stalenessInterval;
@property (strong) id mergePolicy;
- (BOOL)obtainPermanentIDsForObjects:(NSArray<NSManagedObject *> *)objects error:(NSError **)error API_AVAILABLE(ios(3.0));
- (void)mergeChangesFromContextDidSaveNotification:(NSNotification *)notification API_AVAILABLE(ios(3.0));
@end
NS_ASSUME_NONNULL_END
