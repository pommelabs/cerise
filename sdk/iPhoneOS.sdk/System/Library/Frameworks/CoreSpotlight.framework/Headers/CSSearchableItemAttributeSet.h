/* cerise: CSSearchableItemAttributeSet, and the NSUserActivity property that
   carries one. */
#import <CoreSpotlight/CSBase.h>
NS_ASSUME_NONNULL_BEGIN
@interface CSSearchableItemAttributeSet : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithItemContentType:(NSString *)itemContentType;
@property (nullable, copy) NSString *displayName;
@property (nullable, copy) NSArray<NSString *> *alternateNames;
@property (nullable, copy) NSString *path;
@property (nullable, strong) NSURL *contentURL;
@property (nullable, strong) NSURL *thumbnailURL;
@property (nullable, copy) NSData *thumbnailData;
@property (nullable, copy) NSString *relatedUniqueIdentifier;
@property (nullable, strong) NSDate *metadataModificationDate;
@property (nullable, copy) NSString *contentType;
@property (nullable, copy) NSArray<NSString *> *contentTypeTree;
@property (nullable, copy) NSArray<NSString *> *keywords;
@property (nullable, copy) NSString *title;
@property (nullable, copy) NSString *version;
@property (nullable, copy) NSString *domainIdentifier;
@property (nullable, copy) NSString *contentDescription;
@property (nullable, strong) NSDate *contentCreationDate;
@property (nullable, strong) NSDate *contentModificationDate;
@property (nullable, copy) NSString *textContent;
@property (nullable, strong) NSNumber *rankingHint;
@end
@interface NSUserActivity (CSSearchableItemAttributeSet)
@property (nullable, copy) CSSearchableItemAttributeSet *contentAttributeSet;
@end
NS_ASSUME_NONNULL_END
