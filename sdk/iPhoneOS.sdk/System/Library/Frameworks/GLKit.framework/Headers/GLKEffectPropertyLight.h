/* cerise: Written from Apple's GLKit documentation. */
#import <GLKit/GLKEffectProperty.h>
#import <GLKit/GLKEffectPropertyTransform.h>
#import <GLKit/GLKMathTypes.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(GLint, GLKLightingType) {
    GLKLightingTypePerVertex,
    GLKLightingTypePerPixel,
};
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKEffectPropertyLight : GLKEffectProperty
@property (nonatomic, assign) GLboolean enabled;
@property (nonatomic, assign) GLKVector4 position;
@property (nonatomic, assign) GLKVector4 ambientColor;
@property (nonatomic, assign) GLKVector4 diffuseColor;
@property (nonatomic, assign) GLKVector4 specularColor;
@property (nonatomic, assign) GLKVector3 spotDirection;
@property (nonatomic, assign) GLfloat spotExponent;
@property (nonatomic, assign) GLfloat spotCutoff;
@property (nonatomic, assign) GLfloat constantAttenuation;
@property (nonatomic, assign) GLfloat linearAttenuation;
@property (nonatomic, assign) GLfloat quadraticAttenuation;
@property (nonatomic, retain) GLKEffectPropertyTransform *transform;
@end
NS_ASSUME_NONNULL_END
