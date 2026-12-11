/* cerise: NSURL, NSURLComponents and NSURLQueryItem. */
#import <Foundation/NSObject.h>
#import <Foundation/NSString.h>
#import <Foundation/NSCharacterSet.h>
@class NSArray<ObjectType>, NSDictionary<KeyType, ObjectType>, NSData, NSError, NSNumber;
NS_ASSUME_NONNULL_BEGIN

typedef NSString *NSURLResourceKey NS_TYPED_EXTENSIBLE_ENUM;
FOUNDATION_EXPORT NSString *const NSURLFileScheme;
FOUNDATION_EXPORT NSURLResourceKey const NSURLNameKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsRegularFileKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsDirectoryKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsSymbolicLinkKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsHiddenKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsExcludedFromBackupKey API_AVAILABLE(ios(5.1));
FOUNDATION_EXPORT NSURLResourceKey const NSURLFileSizeKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLContentModificationDateKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLCreationDateKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLTypeIdentifierKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLLocalizedNameKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsVolumeKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsPackageKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsReadableKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsWritableKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsExecutableKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLContentAccessDateKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLAttributeModificationDateKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLLinkCountKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLParentDirectoryURLKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeURLKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeIdentifierKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsUbiquitousItemKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLUbiquitousItemHasUnresolvedConflictsKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLUbiquitousItemIsDownloadingKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLUbiquitousItemIsUploadedKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLUbiquitousItemIsUploadingKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLUbiquitousItemDownloadingStatusKey API_AVAILABLE(ios(7.0));
typedef NSString *NSURLUbiquitousItemDownloadingStatus NS_TYPED_ENUM;
FOUNDATION_EXPORT NSURLUbiquitousItemDownloadingStatus const NSURLUbiquitousItemDownloadingStatusNotDownloaded API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT NSURLUbiquitousItemDownloadingStatus const NSURLUbiquitousItemDownloadingStatusDownloaded API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT NSURLUbiquitousItemDownloadingStatus const NSURLUbiquitousItemDownloadingStatusCurrent API_AVAILABLE(ios(7.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLHasHiddenExtensionKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLLocalizedTypeDescriptionKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLPreferredIOBlockSizeKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLPathKey API_AVAILABLE(ios(6.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLCanonicalPathKey API_AVAILABLE(ios(10.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLAddedToDirectoryDateKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLDocumentIdentifierKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLFileResourceIdentifierKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLFileAllocatedSizeKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLTotalFileSizeKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLTotalFileAllocatedSizeKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLIsAliasFileKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeLocalizedFormatDescriptionKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeTotalCapacityKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeAvailableCapacityKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeResourceCountKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeNameKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeLocalizedNameKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeIsReadOnlyKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeIsRemovableKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeIsInternalKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeIsLocalKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeUUIDStringKey API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeAvailableCapacityForImportantUsageKey API_AVAILABLE(ios(11.0));
FOUNDATION_EXPORT NSURLResourceKey const NSURLVolumeAvailableCapacityForOpportunisticUsageKey API_AVAILABLE(ios(11.0));

NS_SWIFT_SENDABLE
typedef NS_OPTIONS(NSUInteger, NSURLBookmarkCreationOptions) {
    NSURLBookmarkCreationMinimalBookmark = (1UL << 9),
    NSURLBookmarkCreationSuitableForBookmarkFile = (1UL << 10),
    NSURLBookmarkCreationWithSecurityScope API_UNAVAILABLE(ios) = (1UL << 11),
    NSURLBookmarkCreationSecurityScopeAllowOnlyReadAccess API_UNAVAILABLE(ios) = (1UL << 12),
    NSURLBookmarkCreationWithoutImplicitSecurityScope API_AVAILABLE(ios(14.0)) = (1UL << 29),
} API_AVAILABLE(ios(4.0));
typedef NS_OPTIONS(NSUInteger, NSURLBookmarkResolutionOptions) {
    NSURLBookmarkResolutionWithoutUI = (1UL << 8),
    NSURLBookmarkResolutionWithoutMounting = (1UL << 9),
    NSURLBookmarkResolutionWithSecurityScope API_UNAVAILABLE(ios) = (1UL << 10),
    NSURLBookmarkResolutionWithoutImplicitStartAccessing API_AVAILABLE(ios(14.0)) = (1UL << 15),
} API_AVAILABLE(ios(4.0));
@interface NSURL : NSObject <NSSecureCoding, NSCopying>
- (nullable instancetype)initWithScheme:(NSString *)scheme host:(nullable NSString *)host path:(NSString *)path;
- (instancetype)initFileURLWithPath:(NSString *)path isDirectory:(BOOL)isDir relativeToURL:(nullable NSURL *)baseURL NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(9.0));
- (instancetype)initFileURLWithPath:(NSString *)path relativeToURL:(nullable NSURL *)baseURL NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(9.0));
- (instancetype)initFileURLWithPath:(NSString *)path isDirectory:(BOOL)isDir;
- (instancetype)initFileURLWithPath:(NSString *)path;
+ (NSURL *)fileURLWithPath:(NSString *)path isDirectory:(BOOL)isDir relativeToURL:(nullable NSURL *)baseURL API_AVAILABLE(ios(9.0));
+ (NSURL *)fileURLWithPath:(NSString *)path relativeToURL:(nullable NSURL *)baseURL API_AVAILABLE(ios(9.0));
+ (NSURL *)fileURLWithPath:(NSString *)path isDirectory:(BOOL)isDir;
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (instancetype)initFileURLWithFileSystemRepresentation:(const char *)path isDirectory:(BOOL)isDir relativeToURL:(nullable NSURL *)baseURL NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(7.0));
+ (NSURL *)fileURLWithFileSystemRepresentation:(const char *)path isDirectory:(BOOL)isDir relativeToURL:(nullable NSURL *)baseURL API_AVAILABLE(ios(7.0));
- (nullable instancetype)initWithString:(NSString *)URLString;
- (nullable instancetype)initWithString:(NSString *)URLString relativeToURL:(nullable NSURL *)baseURL NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithString:(NSString *)URLString encodingInvalidCharacters:(BOOL)encodingInvalidCharacters API_AVAILABLE(ios(17.0));
+ (nullable instancetype)URLWithString:(NSString *)URLString;
+ (nullable instancetype)URLWithString:(NSString *)URLString relativeToURL:(nullable NSURL *)baseURL;
+ (nullable instancetype)URLWithString:(NSString *)URLString encodingInvalidCharacters:(BOOL)encodingInvalidCharacters API_AVAILABLE(ios(17.0));
- (instancetype)initWithDataRepresentation:(NSData *)data relativeToURL:(nullable NSURL *)baseURL NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(9.0));
+ (NSURL *)URLWithDataRepresentation:(NSData *)data relativeToURL:(nullable NSURL *)baseURL API_AVAILABLE(ios(9.0));
@property (readonly, copy) NSData *dataRepresentation API_AVAILABLE(ios(9.0));
@property (nullable, readonly, copy) NSString *absoluteString;
@property (readonly, copy) NSString *relativeString;
@property (nullable, readonly, copy) NSURL *baseURL;
@property (nullable, readonly, copy) NSURL *absoluteURL;
@property (nullable, readonly, copy) NSString *scheme;
@property (nullable, readonly, copy) NSString *resourceSpecifier;
@property (nullable, readonly, copy) NSString *host;
@property (nullable, readonly, copy) NSNumber *port;
@property (nullable, readonly, copy) NSString *user;
@property (nullable, readonly, copy) NSString *password;
@property (nullable, readonly, copy) NSString *path;
@property (nullable, readonly, copy) NSString *fragment;
@property (nullable, readonly, copy) NSString *query;
@property (nullable, readonly, copy) NSString *relativePath;
@property (readonly) BOOL hasDirectoryPath API_AVAILABLE(ios(9.0));
- (BOOL)getFileSystemRepresentation:(char *)buffer maxLength:(NSUInteger)maxBufferLength API_AVAILABLE(ios(7.0));
@property (readonly) const char *fileSystemRepresentation NS_RETURNS_INNER_POINTER API_AVAILABLE(ios(7.0));
@property (readonly, getter=isFileURL) BOOL fileURL;
@property (nullable, readonly, copy) NSURL *standardizedURL;
@property (nullable, readonly, copy) NSURL *filePathURL API_AVAILABLE(ios(4.0));
- (BOOL)checkResourceIsReachableAndReturnError:(NSError **)error API_AVAILABLE(ios(4.0));
- (BOOL)getResourceValue:(out id _Nullable * _Nonnull)value forKey:(NSURLResourceKey)key error:(out NSError **)error API_AVAILABLE(ios(4.0));
- (nullable NSDictionary<NSURLResourceKey, id> *)resourceValuesForKeys:(NSArray<NSURLResourceKey> *)keys error:(NSError **)error API_AVAILABLE(ios(4.0));
- (BOOL)setResourceValue:(nullable id)value forKey:(NSURLResourceKey)key error:(NSError **)error API_AVAILABLE(ios(4.0));
- (BOOL)setResourceValues:(NSDictionary<NSURLResourceKey, id> *)keyedValues error:(NSError **)error API_AVAILABLE(ios(4.0));
- (BOOL)startAccessingSecurityScopedResource API_AVAILABLE(ios(8.0));
- (void)stopAccessingSecurityScopedResource API_AVAILABLE(ios(8.0));
- (nullable NSData *)bookmarkDataWithOptions:(NSURLBookmarkCreationOptions)options includingResourceValuesForKeys:(nullable NSArray<NSURLResourceKey> *)keys relativeToURL:(nullable NSURL *)relativeURL error:(NSError **)error API_AVAILABLE(ios(4.0));
- (nullable instancetype)initByResolvingBookmarkData:(NSData *)bookmarkData options:(NSURLBookmarkResolutionOptions)options relativeToURL:(nullable NSURL *)relativeURL bookmarkDataIsStale:(BOOL * _Nullable)isStale error:(NSError **)error API_AVAILABLE(ios(4.0));
+ (nullable instancetype)URLByResolvingBookmarkData:(NSData *)bookmarkData options:(NSURLBookmarkResolutionOptions)options relativeToURL:(nullable NSURL *)relativeURL bookmarkDataIsStale:(BOOL * _Nullable)isStale error:(NSError **)error API_AVAILABLE(ios(4.0));
+ (nullable NSDictionary<NSURLResourceKey, id> *)resourceValuesForKeys:(NSArray<NSURLResourceKey> *)keys fromBookmarkData:(NSData *)bookmarkData API_AVAILABLE(ios(4.0));
@end

@interface NSURL (NSURLPathUtilities)
+ (nullable NSURL *)fileURLWithPathComponents:(NSArray<NSString *> *)components API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSArray<NSString *> *pathComponents API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSString *lastPathComponent API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSString *pathExtension API_AVAILABLE(ios(4.0));
- (nullable NSURL *)URLByAppendingPathComponent:(NSString *)pathComponent API_AVAILABLE(ios(4.0));
- (nullable NSURL *)URLByAppendingPathComponent:(NSString *)pathComponent isDirectory:(BOOL)isDirectory API_AVAILABLE(ios(5.0));
@property (nullable, readonly, copy) NSURL *URLByDeletingLastPathComponent API_AVAILABLE(ios(4.0));
- (nullable NSURL *)URLByAppendingPathExtension:(NSString *)pathExtension API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSURL *URLByDeletingPathExtension API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSURL *URLByStandardizingPath API_AVAILABLE(ios(4.0));
@property (nullable, readonly, copy) NSURL *URLByResolvingSymlinksInPath API_AVAILABLE(ios(4.0));
@end

@interface NSString (NSURLUtilities)
- (nullable NSString *)stringByAddingPercentEncodingWithAllowedCharacters:(NSCharacterSet *)allowedCharacters API_AVAILABLE(ios(7.0));
@property (nullable, readonly, copy) NSString *stringByRemovingPercentEncoding API_AVAILABLE(ios(7.0));
- (nullable NSString *)stringByAddingPercentEscapesUsingEncoding:(NSStringEncoding)enc;
- (nullable NSString *)stringByReplacingPercentEscapesUsingEncoding:(NSStringEncoding)enc;
@end

API_AVAILABLE(ios(8.0))
@interface NSURLQueryItem : NSObject <NSSecureCoding, NSCopying>
- (instancetype)initWithName:(NSString *)name value:(nullable NSString *)value NS_DESIGNATED_INITIALIZER;
+ (instancetype)queryItemWithName:(NSString *)name value:(nullable NSString *)value;
@property (readonly) NSString *name;
@property (nullable, readonly) NSString *value;
@end

API_AVAILABLE(ios(7.0))
@interface NSURLComponents : NSObject <NSCopying>
- (instancetype)init;
- (nullable instancetype)initWithURL:(NSURL *)url resolvingAgainstBaseURL:(BOOL)resolve;
+ (nullable instancetype)componentsWithURL:(NSURL *)url resolvingAgainstBaseURL:(BOOL)resolve;
- (nullable instancetype)initWithString:(NSString *)URLString;
+ (nullable instancetype)componentsWithString:(NSString *)URLString;
@property (nullable, readonly, copy) NSURL *URL;
- (nullable NSURL *)URLRelativeToURL:(nullable NSURL *)baseURL;
@property (nullable, readonly, copy) NSString *string API_AVAILABLE(ios(8.0));
@property (nullable, copy) NSString *scheme;
@property (nullable, copy) NSString *user;
@property (nullable, copy) NSString *password;
@property (nullable, copy) NSString *host;
@property (nullable, copy) NSNumber *port;
@property (nullable, copy) NSString *path;
@property (nullable, copy) NSString *query;
@property (nullable, copy) NSString *fragment;
@property (nullable, copy) NSString *percentEncodedUser;
@property (nullable, copy) NSString *percentEncodedPassword;
@property (nullable, copy) NSString *percentEncodedHost;
@property (nullable, copy) NSString *percentEncodedPath;
@property (nullable, copy) NSString *percentEncodedQuery;
@property (nullable, copy) NSString *percentEncodedFragment;
@property (readonly) NSRange rangeOfScheme API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfUser API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfPassword API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfHost API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfPort API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfPath API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfQuery API_AVAILABLE(ios(9.0));
@property (readonly) NSRange rangeOfFragment API_AVAILABLE(ios(9.0));
@property (nullable, copy) NSArray<NSURLQueryItem *> *queryItems API_AVAILABLE(ios(8.0));
@property (nullable, copy) NSArray<NSURLQueryItem *> *percentEncodedQueryItems API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
