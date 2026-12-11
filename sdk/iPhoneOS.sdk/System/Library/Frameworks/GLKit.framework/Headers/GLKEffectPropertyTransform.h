/* cerise: Written from Apple's GLKit documentation. */
#import <GLKit/GLKEffectProperty.h>
#import <GLKit/GLKMathTypes.h>
NS_ASSUME_NONNULL_BEGIN
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKEffectPropertyTransform : GLKEffectProperty
@property (nonatomic, assign) GLKMatrix4 modelviewMatrix;
@property (nonatomic, assign) GLKMatrix4 projectionMatrix;
@property (nonatomic, readonly) GLKMatrix3 normalMatrix;
@end
NS_ASSUME_NONNULL_END
