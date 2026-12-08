/* cerise: MXMetricPayload, a day of aggregated metrics. Only the payload's
   period and metadata are declared; the metric groups are not yet. */
#import <Foundation/Foundation.h>
#import <MetricKit/MXMetaData.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface MXMetricPayload : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic) NSString *latestApplicationVersion;
@property (readonly, nonatomic) BOOL includesMultipleApplicationVersions;
@property (readonly, strong, nonatomic) NSDate *timeStampBegin;
@property (readonly, strong, nonatomic) NSDate *timeStampEnd;
@property (readonly, strong, nonatomic, nullable) MXMetaData *metaData;
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
NS_ASSUME_NONNULL_END
