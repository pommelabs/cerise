/* cerise: CAFrameRateRange. */
#ifndef CAFRAMERATERANGE_H
#define CAFRAMERATERANGE_H
#include <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
struct CAFrameRateRange {
    float minimum;
    float maximum;
    float preferred;
};
typedef struct CAFrameRateRange CAFrameRateRange;
CA_EXTERN_C_BEGIN
CA_EXTERN const CAFrameRateRange CAFrameRateRangeDefault API_AVAILABLE(ios(15.0));
CA_EXTERN CAFrameRateRange CAFrameRateRangeMake(float minimum, float maximum, float preferred) API_AVAILABLE(ios(15.0));
CA_EXTERN bool CAFrameRateRangeIsEqualToRange(CAFrameRateRange range, CAFrameRateRange other) API_AVAILABLE(ios(15.0));
CA_EXTERN_C_END
NS_ASSUME_NONNULL_END
#endif
