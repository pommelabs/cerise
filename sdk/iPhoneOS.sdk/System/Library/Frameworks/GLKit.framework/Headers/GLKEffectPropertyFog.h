/* cerise: Written from Apple's GLKit documentation. */
#import <GLKit/GLKEffectProperty.h>
#import <GLKit/GLKMathTypes.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(GLint, GLKFogMode) {
    GLKFogModeExp = 0,
    GLKFogModeExp2,
    GLKFogModeLinear,
};
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKEffectPropertyFog : GLKEffectProperty
@property (nonatomic, assign) GLboolean enabled;
@property (nonatomic, assign) GLint mode;
@property (nonatomic, assign) GLKVector4 color;
@property (nonatomic, assign) GLfloat density;
@property (nonatomic, assign) GLfloat start;
@property (nonatomic, assign) GLfloat end;
@end
NS_ASSUME_NONNULL_END
