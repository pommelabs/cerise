/* cerise: Written from Apple's GLKit documentation. */
#import <GLKit/GLKEffectProperty.h>
#import <GLKit/GLKMathTypes.h>
NS_ASSUME_NONNULL_BEGIN
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKEffectPropertyMaterial : GLKEffectProperty
@property (nonatomic, assign) GLKVector4 ambientColor;
@property (nonatomic, assign) GLKVector4 diffuseColor;
@property (nonatomic, assign) GLKVector4 specularColor;
@property (nonatomic, assign) GLKVector4 emissiveColor;
@property (nonatomic, assign) GLfloat shininess;
@end
NS_ASSUME_NONNULL_END
