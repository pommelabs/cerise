/* cerise: NSManagedObjectID, a managed object's identity.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata/nsmanagedobjectid).
 */
#import <CoreData/NSFetchRequest.h>
NS_ASSUME_NONNULL_BEGIN
@class NSEntityDescription;
@class NSPersistentStore;
@interface NSManagedObjectID : NSObject <NSCopying, NSFetchRequestResult>
@property (readonly, strong) NSEntityDescription *entity;
@property (nullable, readonly, weak) NSPersistentStore *persistentStore;
@property (readonly, getter=isTemporaryID) BOOL temporaryID;
- (NSURL *)URIRepresentation;
@end
NS_ASSUME_NONNULL_END
