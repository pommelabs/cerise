/* cerise: CSSearchableItemAttributeSet, and the NSUserActivity property that
   carries one. */
#import <CoreSpotlight/CSBase.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(9.0))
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
@property (nullable, copy) NSString *domainIdentifier API_AVAILABLE(ios(10.0));
@property (nullable, copy) NSString *contentDescription;
@property (nullable, strong) NSDate *contentCreationDate;
@property (nullable, strong) NSDate *contentModificationDate;
@property (nullable, copy) NSString *textContent;
@property (nullable, strong) NSNumber *rankingHint API_AVAILABLE(ios(11.0));
@end
@interface NSUserActivity (CSSearchableItemAttributeSet)
@property (nullable, copy) CSSearchableItemAttributeSet *contentAttributeSet API_AVAILABLE(ios(9.0));
@end
@interface CSSearchableItemAttributeSet (CSMedia)
@property (nullable, copy) NSArray<NSString *> *codecs;
@property (nullable, strong) NSNumber *audioBitRate;
@property (nullable, strong) NSNumber *videoBitRate;
@property (nullable, strong) NSNumber *audioSampleRate;
@property (nullable, strong) NSNumber *audioChannelCount;
@property (nullable, strong) NSNumber *audioTrackNumber;
@property (nullable, strong) NSNumber *duration;
@property (nullable, strong, getter=isStreamable) NSNumber *streamable;
@property (nullable, strong) NSNumber *deliveryType;
@property (nullable, copy) NSString *genre;
@property (nullable, copy) NSString *musicalGenre;
@property (nullable, copy) NSString *album;
@property (nullable, copy) NSString *artist;
@property (nullable, copy) NSArray<NSString *> *performers;
@property (nullable, strong) NSNumber *playCount;
@end
@interface CSSearchableItemAttributeSet (CSGeneral)
@property (nullable, strong) NSDate *addedDate;
@property (nullable, strong) NSDate *lastUsedDate;
@property (nullable, strong) NSNumber *fileSize;
@property (nullable, copy) NSArray<NSString *> *languages;
@property (nullable, strong, getter=isLocal) NSNumber *local;
@end
/* A person an item is by or for. */
API_AVAILABLE(ios(9.0))
@interface CSPerson : NSObject <NSSecureCoding, NSCopying>
- (instancetype)initWithDisplayName:(nullable NSString *)displayName handles:(NSArray<NSString *> *)handles handleIdentifier:(NSString *)handleIdentifier;
@property (nonatomic, readonly, copy, nullable) NSString *displayName;
@property (nonatomic, readonly, copy) NSArray<NSString *> *handles;
@property (nonatomic, readonly) NSString *handleIdentifier;
@property (nonatomic, copy, nullable) NSString *contactIdentifier;
@end
@interface CSSearchableItemAttributeSet (CSDocuments)
@property (nullable, copy) NSData *HTMLContentData NS_SWIFT_NAME(htmlContentData);
@property (nullable, copy) NSArray<CSPerson *> *authors;
@property (nullable, copy) NSArray<NSString *> *authorNames;
@property (nullable, copy) NSArray<NSString *> *editors;
@property (nullable, copy) NSString *subject;
@property (nullable, copy) NSString *theme;
@end
@interface CSSearchableItemAttributeSet (CSImages)
@property (nullable, strong) NSNumber *pixelWidth;
@property (nullable, strong) NSNumber *pixelHeight;
@end
NS_ASSUME_NONNULL_END
