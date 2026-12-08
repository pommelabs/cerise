/* cerise: UIDocumentPickerViewController. A subset: the picker class, its
   delegate and its options. The UTType-based initializers take private
   Swift names: the UIKit Swift overlay (Documents.swift) gives Swift code
   init(forOpeningContentTypes:asCopy:) with the overlay's UTType value
   type. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
#import <UniformTypeIdentifiers/UTType.h>
NS_ASSUME_NONNULL_BEGIN
@class UIDocumentPickerViewController;

typedef NS_ENUM(NSUInteger, UIDocumentPickerMode) {
    UIDocumentPickerModeImport,
    UIDocumentPickerModeOpen,
    UIDocumentPickerModeExportToService,
    UIDocumentPickerModeMoveToService,
};

NS_SWIFT_UI_ACTOR
@protocol UIDocumentPickerDelegate <NSObject>
@optional
- (void)documentPicker:(UIDocumentPickerViewController *)controller didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls;
- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)controller;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(8.0))
@interface UIDocumentPickerViewController : UIViewController
- (instancetype)initWithDocumentTypes:(NSArray<NSString *> *)allowedUTIs inMode:(UIDocumentPickerMode)mode NS_DESIGNATED_INITIALIZER API_DEPRECATED("Use initForOpeningContentTypes:asCopy:", ios(8.0, 14.0));
- (instancetype)initWithURL:(NSURL *)url inMode:(UIDocumentPickerMode)mode NS_DESIGNATED_INITIALIZER API_DEPRECATED("Use initForExportingURLs:asCopy:", ios(8.0, 14.0));
- (instancetype)initWithURLs:(NSArray<NSURL *> *)urls inMode:(UIDocumentPickerMode)mode NS_DESIGNATED_INITIALIZER API_DEPRECATED("Use initForExportingURLs:asCopy:", ios(11.0, 14.0)) API_AVAILABLE(ios(11.0));
- (instancetype)initForOpeningContentTypes:(NSArray<UTType *> *)contentTypes asCopy:(BOOL)asCopy NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (instancetype)initForOpeningContentTypes:(NSArray<UTType *> *)contentTypes NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (instancetype)initForExportingURLs:(NSArray<NSURL *> *)urls asCopy:(BOOL)asCopy NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(14.0));
- (instancetype)initForExportingURLs:(NSArray<NSURL *> *)urls API_AVAILABLE(ios(14.0));
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nullable, nonatomic, weak) id<UIDocumentPickerDelegate> delegate;
@property (nonatomic, assign, readonly) UIDocumentPickerMode documentPickerMode;
@property (nonatomic, assign) BOOL allowsMultipleSelection API_AVAILABLE(ios(11.0));
@property (nonatomic, assign) BOOL shouldShowFileExtensions API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy) NSURL *directoryURL API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
