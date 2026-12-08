/* cerise: EAGLContext and EAGLSharegroup. */
#import <Foundation/Foundation.h>
#import <OpenGLES/OpenGLESAvailability.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, EAGLRenderingAPI) {
    kEAGLRenderingAPIOpenGLES1 = 1,
    kEAGLRenderingAPIOpenGLES2 = 2,
    kEAGLRenderingAPIOpenGLES3 = 3,
};
EAGL_EXTERN_CLASS
@interface EAGLSharegroup : NSObject
@property (nullable, copy, nonatomic) NSString *debugLabel API_AVAILABLE(ios(6.0));
@end
EAGL_EXTERN_CLASS
@interface EAGLContext : NSObject
- (nullable instancetype)initWithAPI:(EAGLRenderingAPI)api;
- (nullable instancetype)initWithAPI:(EAGLRenderingAPI)api sharegroup:(EAGLSharegroup *)sharegroup;
+ (BOOL)setCurrentContext:(nullable EAGLContext *)context;
+ (nullable EAGLContext *)currentContext;
@property (readonly) EAGLRenderingAPI API;
@property (nonnull, readonly) EAGLSharegroup *sharegroup;
@property (nullable, copy, nonatomic) NSString *debugLabel API_AVAILABLE(ios(6.0));
@property (getter=isMultiThreaded, nonatomic) BOOL multiThreaded API_AVAILABLE(ios(7.1));
@end
NS_ASSUME_NONNULL_END
