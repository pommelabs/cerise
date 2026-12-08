/* cerise: NSMeasurement, from Apple's documentation. It is generic over its
   unit type in Objective-C; Swift imports it without the parameter and
   bridges NSMeasurement<NSUnitDuration *> to Measurement<UnitDuration>, as
   on Apple's platforms. */
#import <Foundation/NSObject.h>
#import <Foundation/NSUnit.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface NSMeasurement<UnitType: NSUnit *> : NSObject <NSCopying, NSSecureCoding>
@property (readonly, copy) UnitType unit;
@property (readonly) double doubleValue;
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithDoubleValue:(double)doubleValue unit:(UnitType)unit NS_DESIGNATED_INITIALIZER;
- (BOOL)canBeConvertedToUnit:(NSUnit *)unit;
- (NSMeasurement *)measurementByConvertingToUnit:(NSUnit *)unit;
- (NSMeasurement<UnitType> *)measurementByAddingMeasurement:(NSMeasurement<UnitType> *)measurement;
- (NSMeasurement<UnitType> *)measurementBySubtractingMeasurement:(NSMeasurement<UnitType> *)measurement;
@end
NS_ASSUME_NONNULL_END
