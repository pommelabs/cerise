/* cerise: Written from Apple's GLKit documentation. */
#import <GLKit/GLKEffectProperty.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(GLint, GLKTextureEnvMode) {
    GLKTextureEnvModeReplace,
    GLKTextureEnvModeModulate,
    GLKTextureEnvModeDecal,
};
typedef NS_ENUM(GLenum, GLKTextureTarget) {
    GLKTextureTarget2D = GL_TEXTURE_2D,
    GLKTextureTargetCubeMap = GL_TEXTURE_CUBE_MAP,
    GLKTextureTargetCt = 2,
};
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKEffectPropertyTexture : GLKEffectProperty
@property (nonatomic, assign) GLboolean enabled;
@property (nonatomic, assign) GLuint name;
@property (nonatomic, assign) GLKTextureTarget target;
@property (nonatomic, assign) GLKTextureEnvMode envMode;
@end
NS_ASSUME_NONNULL_END
