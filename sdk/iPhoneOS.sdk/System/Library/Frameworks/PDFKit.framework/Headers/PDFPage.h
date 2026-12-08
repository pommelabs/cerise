/* cerise: PDFPage, one page of a PDF document. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
@class PDFDocument;
typedef NS_ENUM(NSInteger, PDFDisplayBox) {
    kPDFDisplayBoxMediaBox = 0,
    kPDFDisplayBoxCropBox = 1,
    kPDFDisplayBoxBleedBox = 2,
    kPDFDisplayBoxTrimBox = 3,
    kPDFDisplayBoxArtBox = 4
};
API_AVAILABLE(ios(11.0))
@interface PDFPage : NSObject <NSCopying>
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithImage:(UIImage *)image;
@property (nonatomic, readonly, weak, nullable) PDFDocument *document;
@property (nonatomic, readonly, nullable) CGPDFPageRef pageRef;
@property (nonatomic, readonly, nullable) NSString *label;
@property (nonatomic) NSInteger rotation;
@property (nonatomic, readonly, nullable) NSString *string;
@property (nonatomic, readonly) NSUInteger numberOfCharacters;
- (CGRect)boundsForBox:(PDFDisplayBox)box;
- (void)setBounds:(CGRect)bounds forBox:(PDFDisplayBox)box;
- (void)drawWithBox:(PDFDisplayBox)box toContext:(CGContextRef)context;
- (UIImage *)thumbnailOfSize:(CGSize)size forBox:(PDFDisplayBox)box;
- (nullable NSData *)dataRepresentation;
@end
NS_ASSUME_NONNULL_END
