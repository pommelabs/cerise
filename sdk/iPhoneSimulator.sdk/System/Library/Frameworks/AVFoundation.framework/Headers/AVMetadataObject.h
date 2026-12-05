/* cerise: AVMetadataObject, something a capture session found in its
   video, such as a face or a barcode, and the machine-readable code object.
   Written from Apple's public AVFoundation documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <AVFoundation/AVTime.h>
NS_ASSUME_NONNULL_BEGIN

typedef NSString *AVMetadataObjectType NS_TYPED_ENUM NS_SWIFT_NAME(AVMetadataObject.ObjectType) API_AVAILABLE(ios(6.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeFace NS_SWIFT_NAME(face) API_AVAILABLE(ios(6.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeUPCECode NS_SWIFT_NAME(upce) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeCode39Code NS_SWIFT_NAME(code39) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeCode39Mod43Code NS_SWIFT_NAME(code39Mod43) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeEAN13Code NS_SWIFT_NAME(ean13) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeEAN8Code NS_SWIFT_NAME(ean8) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeCode93Code NS_SWIFT_NAME(code93) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeCode128Code NS_SWIFT_NAME(code128) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypePDF417Code NS_SWIFT_NAME(pdf417) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeQRCode NS_SWIFT_NAME(qr) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeAztecCode NS_SWIFT_NAME(aztec) API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeInterleaved2of5Code NS_SWIFT_NAME(interleaved2of5) API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeITF14Code NS_SWIFT_NAME(itf14) API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT AVMetadataObjectType const AVMetadataObjectTypeDataMatrixCode NS_SWIFT_NAME(dataMatrix) API_AVAILABLE(ios(8.0));

API_AVAILABLE(ios(6.0))
@interface AVMetadataObject : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (readonly) CMTime time;
@property (readonly) CMTime duration;
@property (readonly) CGRect bounds;
@property (readonly) AVMetadataObjectType type;
@end

API_AVAILABLE(ios(7.0))
@interface AVMetadataMachineReadableCodeObject : AVMetadataObject
/* The code's corners, as dictionaries made with CGPointCreateDictionaryRepresentation. */
@property (readonly) NSArray<NSDictionary *> *corners;
@property (readonly, nullable) NSString *stringValue;
@end

NS_ASSUME_NONNULL_END
