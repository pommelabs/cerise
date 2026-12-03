/* cerise: UIDocumentPickerViewController. A subset: the picker class, its
   delegate and its options. The UTType-based initializers are left out:
   cerise has no Objective-C UniformTypeIdentifiers. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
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
@interface UIDocumentPickerViewController : UIViewController
@property (nullable, nonatomic, weak) id<UIDocumentPickerDelegate> delegate;
@property (nonatomic, assign, readonly) UIDocumentPickerMode documentPickerMode;
@property (nonatomic, assign) BOOL allowsMultipleSelection;
@property (nonatomic, assign) BOOL shouldShowFileExtensions;
@property (nullable, nonatomic, copy) NSURL *directoryURL;
@end
NS_ASSUME_NONNULL_END
