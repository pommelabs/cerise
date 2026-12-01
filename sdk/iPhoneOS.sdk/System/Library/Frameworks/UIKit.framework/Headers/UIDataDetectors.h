/* cerise: UIDataDetectors. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, UIDataDetectorTypes) {
    UIDataDetectorTypeNone = 0,
    UIDataDetectorTypePhoneNumber = 1,
    UIDataDetectorTypeLink = 2,
    UIDataDetectorTypeAddress = 4,
    UIDataDetectorTypeCalendarEvent = 8,
    UIDataDetectorTypeShipmentTrackingNumber = 16,
    UIDataDetectorTypeFlightNumber = 32,
    UIDataDetectorTypeLookupSuggestion = 64,
    UIDataDetectorTypeMoney = 0x80,
    UIDataDetectorTypePhysicalValue = 0x100,
    UIDataDetectorTypeAll = -1,
};
NS_ASSUME_NONNULL_END
