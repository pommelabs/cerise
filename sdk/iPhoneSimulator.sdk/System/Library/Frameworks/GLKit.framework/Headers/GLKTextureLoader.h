/* cerise: GLKTextureLoader, which loads images into OpenGL ES textures.
   Written from Apple's GLKit documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <OpenGLES/EAGL.h>
#import <OpenGLES/ES2/gl.h>
#import <GLKit/GLKitBase.h>
NS_ASSUME_NONNULL_BEGIN
GLK_EXTERN NSString *const GLKTextureLoaderApplyPremultiplication API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderGenerateMipmaps API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderOriginBottomLeft API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderGrayscaleAsAlpha API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderSRGB API_AVAILABLE(ios(7.0));
GLK_EXTERN NSString *const GLKTextureLoaderErrorDomain API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderErrorKey API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString *const GLKTextureLoaderGLErrorKey API_AVAILABLE(ios(5.0));
typedef NS_ENUM(GLuint, GLKTextureLoaderError) {
    GLKTextureLoaderErrorFileOrURLNotFound = 0,
    GLKTextureLoaderErrorInvalidNSData = 1,
    GLKTextureLoaderErrorInvalidCGImage = 2,
    GLKTextureLoaderErrorUnknownPathType = 3,
    GLKTextureLoaderErrorUnknownFileType = 4,
    GLKTextureLoaderErrorPVRAtlasUnsupported = 5,
    GLKTextureLoaderErrorCubeMapInvalidNumFiles = 6,
    GLKTextureLoaderErrorCompressedTextureUpload = 7,
    GLKTextureLoaderErrorUncompressedTextureUpload = 8,
    GLKTextureLoaderErrorUnsupportedCubeMapDimensions = 9,
    GLKTextureLoaderErrorUnsupportedBitDepth = 10,
    GLKTextureLoaderErrorUnsupportedPVRFormat = 11,
    GLKTextureLoaderErrorDataPreprocessingFailure = 12,
    GLKTextureLoaderErrorMipmapUnsupported = 13,
    GLKTextureLoaderErrorUnsupportedOrientation = 14,
    GLKTextureLoaderErrorReorientationFailure = 15,
    GLKTextureLoaderErrorAlphaPremultiplicationFailure = 16,
    GLKTextureLoaderErrorInvalidEAGLContext = 17,
    GLKTextureLoaderErrorIncompatibleFormatSRGB = 18,
    GLKTextureLoaderErrorUnsupportedTextureTarget = 19,
};
typedef NS_ENUM(GLint, GLKTextureInfoAlphaState) {
    GLKTextureInfoAlphaStateNone = 0,
    GLKTextureInfoAlphaStateNonPremultiplied,
    GLKTextureInfoAlphaStatePremultiplied,
};
typedef NS_ENUM(GLint, GLKTextureInfoOrigin) {
    GLKTextureInfoOriginUnknown = 0,
    GLKTextureInfoOriginTopLeft,
    GLKTextureInfoOriginBottomLeft,
};
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKTextureInfo : NSObject <NSCopying>
@property (readonly) GLuint name;
@property (readonly) GLenum target;
@property (readonly) GLuint width;
@property (readonly) GLuint height;
@property (readonly) GLuint depth API_AVAILABLE(ios(10.0));
@property (readonly) GLKTextureInfoAlphaState alphaState;
@property (readonly) GLKTextureInfoOrigin textureOrigin;
@property (readonly) BOOL containsMipmaps;
@property (readonly) GLuint mimapLevelCount API_AVAILABLE(ios(10.0));
@property (readonly) GLuint arrayLength API_AVAILABLE(ios(10.0));
@end
typedef void (^GLKTextureLoaderCallback)(GLKTextureInfo *__nullable textureInfo, NSError *__nullable outError);
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKTextureLoader : NSObject
+ (nullable GLKTextureInfo *)textureWithContentsOfFile:(NSString *)path options:(nullable NSDictionary<NSString *, NSNumber *> *)options error:(NSError *__nullable *__nullable)outError;
+ (nullable GLKTextureInfo *)textureWithContentsOfURL:(NSURL *)url options:(nullable NSDictionary<NSString *, NSNumber *> *)options error:(NSError *__nullable *__nullable)outError;
+ (nullable GLKTextureInfo *)textureWithContentsOfData:(NSData *)data options:(nullable NSDictionary<NSString *, NSNumber *> *)options error:(NSError *__nullable *__nullable)outError;
+ (nullable GLKTextureInfo *)textureWithCGImage:(CGImageRef)cgImage options:(nullable NSDictionary<NSString *, NSNumber *> *)options error:(NSError *__nullable *__nullable)outError;
- (instancetype)initWithSharegroup:(EAGLSharegroup *)sharegroup;
- (void)textureWithContentsOfFile:(NSString *)path options:(nullable NSDictionary<NSString *, NSNumber *> *)options queue:(nullable dispatch_queue_t)queue completionHandler:(GLKTextureLoaderCallback)block;
- (void)textureWithContentsOfURL:(NSURL *)url options:(nullable NSDictionary<NSString *, NSNumber *> *)options queue:(nullable dispatch_queue_t)queue completionHandler:(GLKTextureLoaderCallback)block;
- (void)textureWithContentsOfData:(NSData *)data options:(nullable NSDictionary<NSString *, NSNumber *> *)options queue:(nullable dispatch_queue_t)queue completionHandler:(GLKTextureLoaderCallback)block;
- (void)textureWithCGImage:(CGImageRef)cgImage options:(nullable NSDictionary<NSString *, NSNumber *> *)options queue:(nullable dispatch_queue_t)queue completionHandler:(GLKTextureLoaderCallback)block;
@end
NS_ASSUME_NONNULL_END
