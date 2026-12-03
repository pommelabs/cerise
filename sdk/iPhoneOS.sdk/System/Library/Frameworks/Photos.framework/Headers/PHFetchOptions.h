/* cerise: PHFetchOptions, filtering and sorting for fetches. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(8))
@interface PHFetchOptions : NSObject <NSCopying>
@property (nonatomic, strong, nullable) NSPredicate *predicate;
@property (nonatomic, strong, nullable) NSArray<NSSortDescriptor *> *sortDescriptors;
@property (nonatomic, assign) BOOL includeHiddenAssets;
@property (nonatomic, assign) NSUInteger fetchLimit;
@end

NS_ASSUME_NONNULL_END
