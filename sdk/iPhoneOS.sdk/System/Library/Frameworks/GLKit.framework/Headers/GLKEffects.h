/* cerise: GLKit's effects. Written from Apple's GLKit documentation. */
#import <GLKit/GLKitBase.h>
typedef NS_ENUM(GLint, GLKVertexAttrib) {
    GLKVertexAttribPosition,
    GLKVertexAttribNormal,
    GLKVertexAttribColor,
    GLKVertexAttribTexCoord0,
    GLKVertexAttribTexCoord1,
} GLK_API_AVAILABLE;
#import <GLKit/GLKEffectProperty.h>
#import <GLKit/GLKEffectPropertyTransform.h>
#import <GLKit/GLKEffectPropertyLight.h>
#import <GLKit/GLKEffectPropertyMaterial.h>
#import <GLKit/GLKEffectPropertyTexture.h>
#import <GLKit/GLKEffectPropertyFog.h>
#import <GLKit/GLKNamedEffect.h>
#import <GLKit/GLKBaseEffect.h>
