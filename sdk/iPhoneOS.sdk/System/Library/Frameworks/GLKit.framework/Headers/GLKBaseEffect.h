/* cerise: GLKBaseEffect, the fixed-function lighting and texturing of
   OpenGL ES 1 as an effect. Written from Apple's GLKit documentation. */
#import <Foundation/Foundation.h>
#import <GLKit/GLKNamedEffect.h>
#import <GLKit/GLKMathTypes.h>
#import <GLKit/GLKEffectPropertyTransform.h>
#import <GLKit/GLKEffectPropertyLight.h>
#import <GLKit/GLKEffectPropertyMaterial.h>
#import <GLKit/GLKEffectPropertyTexture.h>
#import <GLKit/GLKEffectPropertyFog.h>
NS_ASSUME_NONNULL_BEGIN
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKBaseEffect : NSObject <GLKNamedEffect>
- (void)prepareToDraw;
@property (nonatomic, assign) GLboolean colorMaterialEnabled;
@property (nonatomic, assign) GLboolean lightModelTwoSided;
@property (nonatomic, assign) GLboolean useConstantColor;
@property (nonatomic, readonly) GLKEffectPropertyTransform *transform;
@property (nonatomic, readonly) GLKEffectPropertyLight *light0;
@property (nonatomic, readonly) GLKEffectPropertyLight *light1;
@property (nonatomic, readonly) GLKEffectPropertyLight *light2;
@property (nonatomic, assign) GLKLightingType lightingType;
@property (nonatomic, assign) GLKVector4 lightModelAmbientColor;
@property (nonatomic, readonly) GLKEffectPropertyMaterial *material;
@property (nonatomic, readonly) GLKEffectPropertyTexture *texture2d0;
@property (nonatomic, readonly) GLKEffectPropertyTexture *texture2d1;
@property (nullable, nonatomic, copy) NSArray<GLKEffectPropertyTexture *> *textureOrder;
@property (nonatomic, assign) GLKVector4 constantColor;
@property (nonatomic, readonly) GLKEffectPropertyFog *fog;
@property (nullable, nonatomic, copy) NSString *label;
@end
NS_ASSUME_NONNULL_END
