/* cerise: CMTime, a rational time value (value / timescale seconds). */
#ifndef CMTIME_H
#define CMTIME_H
#include <CoreMedia/CMBase.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED

typedef int64_t CMTimeValue;
typedef int32_t CMTimeScale;
typedef int64_t CMTimeEpoch;

typedef CF_OPTIONS(uint32_t, CMTimeFlags) {
  kCMTimeFlags_Valid = 1UL << 0,
  kCMTimeFlags_HasBeenRounded = 1UL << 1,
  kCMTimeFlags_PositiveInfinity = 1UL << 2,
  kCMTimeFlags_NegativeInfinity = 1UL << 3,
  kCMTimeFlags_Indefinite = 1UL << 4,
  kCMTimeFlags_ImpliedValueFlagsMask =
      kCMTimeFlags_PositiveInfinity | kCMTimeFlags_NegativeInfinity | kCMTimeFlags_Indefinite
};

typedef struct {
  CMTimeValue value;
  CMTimeScale timescale;
  CMTimeFlags flags;
  CMTimeEpoch epoch;
} CMTime;

typedef CF_ENUM(uint32_t, CMTimeRoundingMethod) {
  kCMTimeRoundingMethod_RoundHalfAwayFromZero = 1,
  kCMTimeRoundingMethod_RoundTowardZero = 2,
  kCMTimeRoundingMethod_RoundAwayFromZero = 3,
  kCMTimeRoundingMethod_QuickTime = 4,
  kCMTimeRoundingMethod_RoundTowardPositiveInfinity = 5,
  kCMTimeRoundingMethod_RoundTowardNegativeInfinity = 6,
  kCMTimeRoundingMethod_Default = kCMTimeRoundingMethod_RoundHalfAwayFromZero
};

CM_EXPORT const CMTime kCMTimeInvalid API_AVAILABLE(ios(4.0));
CM_EXPORT const CMTime kCMTimeIndefinite API_AVAILABLE(ios(4.0));
CM_EXPORT const CMTime kCMTimePositiveInfinity API_AVAILABLE(ios(4.0));
CM_EXPORT const CMTime kCMTimeNegativeInfinity API_AVAILABLE(ios(4.0));
CM_EXPORT const CMTime kCMTimeZero API_AVAILABLE(ios(4.0));

CM_EXPORT CMTime CMTimeMake(int64_t value, int32_t timescale) API_AVAILABLE(ios(4.0));
CM_EXPORT CMTime CMTimeMakeWithSeconds(double seconds, int32_t preferredTimescale) API_AVAILABLE(ios(4.0));
CM_EXPORT double CMTimeGetSeconds(CMTime time) API_AVAILABLE(ios(4.0));
CM_EXPORT CMTime CMTimeAdd(CMTime lhs, CMTime rhs) API_AVAILABLE(ios(4.0));
CM_EXPORT CMTime CMTimeSubtract(CMTime lhs, CMTime rhs) API_AVAILABLE(ios(4.0));
CM_EXPORT int32_t CMTimeCompare(CMTime time1, CMTime time2) API_AVAILABLE(ios(4.0));
CM_EXPORT CMTime CMTimeConvertScale(CMTime time, int32_t newTimescale, CMTimeRoundingMethod method) API_AVAILABLE(ios(4.0));

CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
