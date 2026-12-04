/* cerise: NSMeasurement, from Apple's documentation. Swift sees it without
   its generic parameter, as on Apple's platforms. */
#import <Foundation/NSObject.h>
#import <Foundation/NSUnit.h>
NS_ASSUME_NONNULL_BEGIN
@interface NSMeasurement : NSObject <NSCopying, NSSecureCoding>
@property (readonly, copy) NSUnit *unit;
@property (readonly) double doubleValue;
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithDoubleValue:(double)doubleValue unit:(NSUnit *)unit NS_DESIGNATED_INITIALIZER;
- (BOOL)canBeConvertedToUnit:(NSUnit *)unit;
- (NSMeasurement *)measurementByConvertingToUnit:(NSUnit *)unit;
- (NSMeasurement *)measurementByAddingMeasurement:(NSMeasurement *)measurement;
- (NSMeasurement *)measurementBySubtractingMeasurement:(NSMeasurement *)measurement;
@end
NS_ASSUME_NONNULL_END
