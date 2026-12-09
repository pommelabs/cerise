/* cerise: NSFetchRequest, the criteria for fetching managed objects.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata/nsfetchrequest).
 */
#import <CoreData/CoreDataDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class NSEntityDescription;
@class NSManagedObjectContext;
@class NSPersistentStore;
@protocol NSFetchRequestResult <NSObject>
@end
@interface NSNumber (NSFetchedResultSupport) <NSFetchRequestResult>
@end
@interface NSDictionary (NSFetchedResultSupport) <NSFetchRequestResult>
@end
typedef NS_OPTIONS(NSUInteger, NSFetchRequestResultType) {
	NSManagedObjectResultType = 0x00,
	NSManagedObjectIDResultType = 0x01,
	NSDictionaryResultType = 0x02,
	NSCountResultType = 0x04,
};
@interface NSFetchRequest : NSObject <NSCoding, NSCopying>
+ (instancetype)fetchRequestWithEntityName:(NSString *)entityName API_AVAILABLE(ios(4.0));
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithEntityName:(NSString *)entityName API_AVAILABLE(ios(4.0));
@property (nullable, nonatomic, strong) NSEntityDescription *entity;
@property (nullable, nonatomic, readonly, strong) NSString *entityName API_AVAILABLE(ios(4.0));
@property (nullable, nonatomic, strong) NSPredicate *predicate;
@property (nullable, nonatomic, strong) NSArray<NSSortDescriptor *> *sortDescriptors;
@property (nonatomic) NSUInteger fetchLimit;
@property (nullable, nonatomic, strong) NSArray<NSPersistentStore *> *affectedStores;
@property (nonatomic) NSFetchRequestResultType resultType;
@property (nonatomic) BOOL includesSubentities;
@property (nonatomic) BOOL includesPropertyValues;
@property (nonatomic) BOOL returnsObjectsAsFaults;
@property (nullable, nonatomic, copy) NSArray<NSString *> *relationshipKeyPathsForPrefetching;
@property (nonatomic) BOOL includesPendingChanges;
@property (nullable, nonatomic, copy) NSArray *propertiesToFetch;
@property (nonatomic) NSUInteger fetchOffset;
@property (nonatomic) NSUInteger fetchBatchSize;
@property (nonatomic) BOOL returnsDistinctResults;
@property (nonatomic) BOOL shouldRefreshRefetchedObjects API_AVAILABLE(ios(5.0));
@end
NS_ASSUME_NONNULL_END
