/* cerise: PDFDocument, a PDF file's pages, text and metadata. */
#import <Foundation/Foundation.h>
#import <PDFKit/PDFPage.h>
NS_ASSUME_NONNULL_BEGIN
@protocol PDFDocumentDelegate <NSObject>
@end
API_AVAILABLE(ios(11.0))
@interface PDFDocument : NSObject <NSCopying>
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithURL:(NSURL *)url;
- (nullable instancetype)initWithData:(NSData *)data;
@property (nonatomic, readonly, nullable) NSURL *documentURL;
@property (nonatomic, readonly, nullable) CGPDFDocumentRef documentRef;
@property (nonatomic, copy, nullable) NSDictionary *documentAttributes;
@property (nonatomic, readonly) NSInteger majorVersion;
@property (nonatomic, readonly) NSInteger minorVersion;
@property (nonatomic, readonly) BOOL isEncrypted;
@property (nonatomic, readonly) BOOL isLocked;
@property (nonatomic, readonly, nullable) NSString *string;
@property (nonatomic, weak, nullable) id<PDFDocumentDelegate> delegate;
@property (nonatomic, readonly) NSUInteger pageCount;
- (nullable PDFPage *)pageAtIndex:(NSUInteger)index;
- (NSUInteger)indexForPage:(PDFPage *)page;
- (void)insertPage:(PDFPage *)page atIndex:(NSUInteger)index;
- (void)removePageAtIndex:(NSUInteger)index;
- (BOOL)unlockWithPassword:(NSString *)password;
- (nullable NSData *)dataRepresentation;
- (BOOL)writeToFile:(NSString *)path;
- (BOOL)writeToURL:(NSURL *)url;
@end
NS_ASSUME_NONNULL_END
