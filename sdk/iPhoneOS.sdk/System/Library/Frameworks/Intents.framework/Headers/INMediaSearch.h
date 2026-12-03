/* cerise: INMediaSearch, what the user asked SiriKit to find. */
#import <Intents/IntentsDefines.h>
#import <Intents/INMediaItem.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, INMediaReference) {
    INMediaReferenceUnknown = 0,
    INMediaReferenceCurrentlyPlaying,
    INMediaReferenceMy API_AVAILABLE(ios(14.0)),
} API_AVAILABLE(ios(13.0));
typedef NS_ENUM(NSInteger, INMediaSortOrder) {
    INMediaSortOrderUnknown = 0,
    INMediaSortOrderNewest,
    INMediaSortOrderOldest,
    INMediaSortOrderBest,
    INMediaSortOrderWorst,
    INMediaSortOrderPopular,
    INMediaSortOrderUnpopular,
    INMediaSortOrderTrending,
    INMediaSortOrderRecommended,
} API_AVAILABLE(ios(13.0));
INTENTS_EXTERN API_AVAILABLE(ios(13.0))
@interface INMediaSearch : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithMediaType:(INMediaItemType)mediaType
                        sortOrder:(INMediaSortOrder)sortOrder
                        mediaName:(nullable NSString *)mediaName
                       artistName:(nullable NSString *)artistName
                        albumName:(nullable NSString *)albumName
                       genreNames:(nullable NSArray<NSString *> *)genreNames
                        moodNames:(nullable NSArray<NSString *> *)moodNames
                        reference:(INMediaReference)reference
                  mediaIdentifier:(nullable NSString *)mediaIdentifier;
@property (readonly, assign, NS_NONATOMIC_IOSONLY) INMediaItemType mediaType;
@property (readonly, assign, NS_NONATOMIC_IOSONLY) INMediaSortOrder sortOrder;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *mediaName;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *artistName;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *albumName;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSArray<NSString *> *genreNames;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSArray<NSString *> *moodNames;
@property (readonly, assign, NS_NONATOMIC_IOSONLY) INMediaReference reference;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *mediaIdentifier;
@end
NS_ASSUME_NONNULL_END
