/* cerise: printing: UIPrintInfo, UIPrintInteractionController, print
   formatters and page renderers. Written from Apple's UIKit
   documentation. cerise has no printers: presenting the print panel
   reports that nothing was printed. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
@class UIPrintInteractionController, UIPrintPageRenderer, UIBarButtonItem;
typedef NS_ENUM(NSInteger, UIPrintInfoOutputType) {
    UIPrintInfoOutputGeneral,
    UIPrintInfoOutputPhoto,
    UIPrintInfoOutputGrayscale,
    UIPrintInfoOutputPhotoGrayscale API_AVAILABLE(ios(7.0)),
} NS_SWIFT_NAME(UIPrintInfo.OutputType);
typedef NS_ENUM(NSInteger, UIPrintInfoOrientation) {
    UIPrintInfoOrientationPortrait,
    UIPrintInfoOrientationLandscape,
} NS_SWIFT_NAME(UIPrintInfo.Orientation);
typedef NS_ENUM(NSInteger, UIPrintInfoDuplex) {
    UIPrintInfoDuplexNone,
    UIPrintInfoDuplexLongEdge,
    UIPrintInfoDuplexShortEdge,
} NS_SWIFT_NAME(UIPrintInfo.Duplex);
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIPrintInfo : NSObject <NSCopying, NSCoding>
- (instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
+ (UIPrintInfo *)printInfo;
+ (UIPrintInfo *)printInfoWithDictionary:(nullable NSDictionary *)dictionary;
@property (nullable, nonatomic, copy) NSString *printerID;
@property (nonatomic, copy) NSString *jobName;
@property (nonatomic) UIPrintInfoOutputType outputType;
@property (nonatomic) UIPrintInfoOrientation orientation;
@property (nonatomic) UIPrintInfoDuplex duplex;
@property (nonatomic, readonly) NSDictionary *dictionaryRepresentation;
@end
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIPrintFormatter : NSObject <NSCopying>
@property (nullable, nonatomic, readonly, weak) UIPrintPageRenderer *printPageRenderer;
- (void)removeFromPrintPageRenderer;
@property (nonatomic) CGFloat maximumContentHeight;
@property (nonatomic) CGFloat maximumContentWidth;
@property (nonatomic) UIEdgeInsets perPageContentInsets;
@property (nonatomic) NSInteger startPage;
@property (nonatomic, readonly) NSInteger pageCount;
- (CGRect)rectForPageAtIndex:(NSInteger)pageIndex;
- (void)drawInRect:(CGRect)rect forPageAtIndex:(NSInteger)pageIndex;
@end
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIViewPrintFormatter : UIPrintFormatter
@property (nonatomic, readonly) UIView *view;
@end
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIMarkupTextPrintFormatter : UIPrintFormatter
- (instancetype)initWithMarkupText:(NSString *)markupText;
@property (nullable, nonatomic, copy) NSString *markupText;
@end
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIPrintPageRenderer : NSObject
@property (nonatomic) CGFloat headerHeight;
@property (nonatomic) CGFloat footerHeight;
@property (nonatomic, readonly) CGRect paperRect;
@property (nonatomic, readonly) CGRect printableRect;
@property (nullable, atomic, copy) NSArray<UIPrintFormatter *> *printFormatters;
- (nullable NSArray<UIPrintFormatter *> *)printFormattersForPageAtIndex:(NSInteger)pageIndex;
- (void)addPrintFormatter:(UIPrintFormatter *)formatter startingAtPageAtIndex:(NSInteger)pageIndex;
@property (nonatomic, readonly) NSInteger numberOfPages;
- (void)prepareForDrawingPages:(NSRange)range;
- (void)drawPageAtIndex:(NSInteger)pageIndex inRect:(CGRect)printableRect;
- (void)drawPrintFormatter:(UIPrintFormatter *)printFormatter forPageAtIndex:(NSInteger)pageIndex;
- (void)drawHeaderForPageAtIndex:(NSInteger)pageIndex inRect:(CGRect)headerRect;
- (void)drawContentForPageAtIndex:(NSInteger)pageIndex inRect:(CGRect)contentRect;
- (void)drawFooterForPageAtIndex:(NSInteger)pageIndex inRect:(CGRect)footerRect;
@end
typedef void (^UIPrintInteractionCompletionHandler)(UIPrintInteractionController *printInteractionController, BOOL completed, NSError * _Nullable error) NS_SWIFT_UI_ACTOR;
NS_SWIFT_UI_ACTOR
@protocol UIPrintInteractionControllerDelegate <NSObject>
@optional
- (nullable UIViewController *)printInteractionControllerParentViewController:(UIPrintInteractionController *)printInteractionController;
- (void)printInteractionControllerWillPresentPrinterOptions:(UIPrintInteractionController *)printInteractionController;
- (void)printInteractionControllerDidDismissPrinterOptions:(UIPrintInteractionController *)printInteractionController;
- (void)printInteractionControllerWillStartJob:(UIPrintInteractionController *)printInteractionController;
- (void)printInteractionControllerDidFinishJob:(UIPrintInteractionController *)printInteractionController;
@end
UIKIT_EXTERN API_AVAILABLE(ios(4.2)) NS_SWIFT_UI_ACTOR
@interface UIPrintInteractionController : NSObject
@property (class, nonatomic, readonly, getter=isPrintingAvailable) BOOL printingAvailable;
@property (class, nonatomic, readonly) UIPrintInteractionController *sharedPrintController NS_SWIFT_NAME(shared);
@property (nullable, nonatomic, strong) UIPrintInfo *printInfo;
@property (nullable, nonatomic, weak) id<UIPrintInteractionControllerDelegate> delegate;
@property (nonatomic) BOOL showsNumberOfCopies API_AVAILABLE(ios(7.0));
@property (nonatomic) BOOL showsPaperSelectionForLoadedPapers API_AVAILABLE(ios(8.0));
@property (nullable, nonatomic, strong) UIPrintPageRenderer *printPageRenderer;
@property (nullable, nonatomic, strong) UIPrintFormatter *printFormatter;
@property (nullable, nonatomic, copy) id printingItem;
@property (nullable, nonatomic, copy) NSArray *printingItems;
- (BOOL)presentAnimated:(BOOL)animated completionHandler:(nullable UIPrintInteractionCompletionHandler)completion;
- (BOOL)presentFromRect:(CGRect)rect inView:(UIView *)view animated:(BOOL)animated completionHandler:(nullable UIPrintInteractionCompletionHandler)completion;
- (BOOL)presentFromBarButtonItem:(UIBarButtonItem *)item animated:(BOOL)animated completionHandler:(nullable UIPrintInteractionCompletionHandler)completion;
- (void)dismissAnimated:(BOOL)animated;
@end
@interface UIView (UIPrintFormatter)
- (UIViewPrintFormatter *)viewPrintFormatter;
- (void)drawRect:(CGRect)rect forViewPrintFormatter:(UIViewPrintFormatter *)formatter;
@end
NS_ASSUME_NONNULL_END
