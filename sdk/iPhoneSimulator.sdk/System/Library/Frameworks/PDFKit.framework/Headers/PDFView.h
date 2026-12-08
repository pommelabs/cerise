/* cerise: PDFView, which shows a PDF document's pages and scrolls them. */
#import <UIKit/UIKit.h>
#import <PDFKit/PDFDocument.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, PDFDisplayMode) {
    kPDFDisplaySinglePage = 0,
    kPDFDisplaySinglePageContinuous = 1,
    kPDFDisplayTwoUp = 2,
    kPDFDisplayTwoUpContinuous = 3
};
typedef NS_ENUM(NSInteger, PDFDisplayDirection) {
    kPDFDisplayDirectionVertical = 0,
    kPDFDisplayDirectionHorizontal = 1
};
extern NSNotificationName const PDFViewDocumentChangedNotification API_AVAILABLE(ios(11.0));
extern NSNotificationName const PDFViewPageChangedNotification API_AVAILABLE(ios(11.0));
extern NSNotificationName const PDFViewScaleChangedNotification API_AVAILABLE(ios(11.0));
API_AVAILABLE(ios(11.0))
@interface PDFView : UIView
@property (nonatomic, strong, nullable) PDFDocument *document;
@property (nonatomic) PDFDisplayMode displayMode;
@property (nonatomic) PDFDisplayDirection displayDirection;
@property (nonatomic) PDFDisplayBox displayBox;
@property (nonatomic) BOOL autoScales;
@property (nonatomic) CGFloat scaleFactor;
@property (nonatomic) CGFloat minScaleFactor;
@property (nonatomic) CGFloat maxScaleFactor;
@property (nonatomic, readonly) CGFloat scaleFactorForSizeToFit;
@property (nonatomic, readonly, nullable) PDFPage *currentPage;
@property (nonatomic, copy, nullable) UIColor *backgroundColor;
@property (nonatomic) UIEdgeInsets pageBreakMargins;
- (void)goToPage:(PDFPage *)page;
- (void)goToFirstPage:(nullable id)sender;
- (void)goToLastPage:(nullable id)sender;
- (void)goToNextPage:(nullable id)sender;
- (void)goToPreviousPage:(nullable id)sender;
@property (nonatomic, readonly) BOOL canGoToNextPage;
@property (nonatomic, readonly) BOOL canGoToPreviousPage;
@end
NS_ASSUME_NONNULL_END
