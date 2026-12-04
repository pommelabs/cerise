/* cerise: the Objective-C runtime API (see Apple's Objective-C Runtime
   reference). */
#ifndef _CERISE_OBJC_RUNTIME_H_
#define _CERISE_OBJC_RUNTIME_H_
#include <objc/objc.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

typedef struct objc_method *Method;
typedef struct objc_ivar *Ivar;
typedef struct objc_category *Category;
/* The characters of Objective-C type encodings, as listed in Apple's
   "Type Encodings" page of the Objective-C Runtime Programming Guide. */
#define _C_ID       '@'
#define _C_CLASS    '#'
#define _C_SEL      ':'
#define _C_CHR      'c'
#define _C_UCHR     'C'
#define _C_SHT      's'
#define _C_USHT     'S'
#define _C_INT      'i'
#define _C_UINT     'I'
#define _C_LNG      'l'
#define _C_ULNG     'L'
#define _C_LNG_LNG  'q'
#define _C_ULNG_LNG 'Q'
#define _C_FLT      'f'
#define _C_DBL      'd'
#define _C_BFLD     'b'
#define _C_BOOL     'B'
#define _C_VOID     'v'
#define _C_UNDEF    '?'
#define _C_PTR      '^'
#define _C_CHARPTR  '*'
#define _C_ATOM     '%'
#define _C_ARY_B    '['
#define _C_ARY_E    ']'
#define _C_UNION_B  '('
#define _C_UNION_E  ')'
#define _C_STRUCT_B '{'
#define _C_STRUCT_E '}'
#define _C_VECTOR   '!'
#define _C_CONST    'r'

typedef struct objc_property *objc_property_t;
#ifdef __OBJC__
@class Protocol;
#else
typedef struct objc_object Protocol;
#endif

struct objc_method_description {
	SEL _Nullable name;
	char *_Nullable types;
};
typedef struct {
	const char *_Nonnull name;
	const char *_Nonnull value;
} objc_property_attribute_t;

/* As on iOS (OBJC_ENUM): Swift imports it as an enum, so code can pass
   .OBJC_ASSOCIATION_RETAIN. */
typedef enum __attribute__((enum_extensibility(open))) objc_AssociationPolicy : uintptr_t objc_AssociationPolicy;
enum objc_AssociationPolicy : uintptr_t {
	OBJC_ASSOCIATION_ASSIGN = 0,
	OBJC_ASSOCIATION_RETAIN_NONATOMIC = 1,
	OBJC_ASSOCIATION_COPY_NONATOMIC = 3,
	OBJC_ASSOCIATION_RETAIN = 01401,
	OBJC_ASSOCIATION_COPY = 01403
};

/* Objects */
OBJC_EXPORT Class _Nullable object_getClass(id _Nullable obj);
OBJC_EXPORT Class _Nullable object_setClass(id _Nullable obj, Class _Nonnull cls);
OBJC_EXPORT BOOL object_isClass(id _Nullable obj);
OBJC_EXPORT id _Nullable object_getIvar(id _Nullable obj, Ivar _Nonnull ivar);
OBJC_EXPORT void object_setIvar(id _Nullable obj, Ivar _Nonnull ivar, id _Nullable value);

/* Classes */
OBJC_EXPORT Class _Nullable objc_getClass(const char *_Nonnull name);
OBJC_EXPORT Class _Nullable objc_getMetaClass(const char *_Nonnull name);
OBJC_EXPORT Class _Nullable objc_lookUpClass(const char *_Nonnull name);
OBJC_EXPORT Class _Nonnull objc_getRequiredClass(const char *_Nonnull name);
OBJC_EXPORT int objc_getClassList(Class _Nonnull *_Nullable buffer, int bufferCount);
OBJC_EXPORT Class _Nonnull *_Nullable objc_copyClassList(unsigned int *_Nullable outCount);
OBJC_EXPORT const char *_Nonnull class_getName(Class _Nullable cls);
OBJC_EXPORT BOOL class_isMetaClass(Class _Nullable cls);
OBJC_EXPORT Class _Nullable class_getSuperclass(Class _Nullable cls);
OBJC_EXPORT int class_getVersion(Class _Nullable cls);
OBJC_EXPORT void class_setVersion(Class _Nullable cls, int version);
OBJC_EXPORT size_t class_getInstanceSize(Class _Nullable cls);
OBJC_EXPORT Ivar _Nullable class_getInstanceVariable(Class _Nullable cls, const char *_Nonnull name);
OBJC_EXPORT Ivar _Nullable class_getClassVariable(Class _Nullable cls, const char *_Nonnull name);
OBJC_EXPORT Ivar _Nonnull *_Nullable class_copyIvarList(Class _Nullable cls, unsigned int *_Nullable outCount);
OBJC_EXPORT Method _Nullable class_getInstanceMethod(Class _Nullable cls, SEL _Nonnull name);
OBJC_EXPORT Method _Nullable class_getClassMethod(Class _Nullable cls, SEL _Nonnull name);
OBJC_EXPORT IMP _Nullable class_getMethodImplementation(Class _Nullable cls, SEL _Nonnull name);
OBJC_EXPORT BOOL class_respondsToSelector(Class _Nullable cls, SEL _Nonnull sel);
OBJC_EXPORT Method _Nonnull *_Nullable class_copyMethodList(Class _Nullable cls, unsigned int *_Nullable outCount);
OBJC_EXPORT BOOL class_conformsToProtocol(Class _Nullable cls, Protocol *_Nullable protocol);
OBJC_EXPORT Protocol *__unsafe_unretained _Nonnull *_Nullable class_copyProtocolList(Class _Nullable cls, unsigned int *_Nullable outCount);
OBJC_EXPORT objc_property_t _Nullable class_getProperty(Class _Nullable cls, const char *_Nonnull name);
OBJC_EXPORT objc_property_t _Nonnull *_Nullable class_copyPropertyList(Class _Nullable cls, unsigned int *_Nullable outCount);
OBJC_EXPORT BOOL class_addMethod(Class _Nullable cls, SEL _Nonnull name, IMP _Nonnull imp, const char *_Nullable types);
OBJC_EXPORT IMP _Nullable class_replaceMethod(Class _Nullable cls, SEL _Nonnull name, IMP _Nonnull imp, const char *_Nullable types);
OBJC_EXPORT BOOL class_addIvar(Class _Nullable cls, const char *_Nonnull name, size_t size, uint8_t alignment, const char *_Nullable types);
OBJC_EXPORT BOOL class_addProtocol(Class _Nullable cls, Protocol *_Nonnull protocol);
OBJC_EXPORT BOOL class_addProperty(Class _Nullable cls, const char *_Nonnull name, const objc_property_attribute_t *_Nullable attributes, unsigned int attributeCount);
OBJC_EXPORT id _Nullable class_createInstance(Class _Nullable cls, size_t extraBytes);
OBJC_EXPORT Class _Nullable objc_allocateClassPair(Class _Nullable superclass, const char *_Nonnull name, size_t extraBytes);
OBJC_EXPORT void objc_registerClassPair(Class _Nonnull cls);
OBJC_EXPORT void objc_disposeClassPair(Class _Nonnull cls);

/* Methods */
OBJC_EXPORT SEL _Nonnull method_getName(Method _Nonnull m);
OBJC_EXPORT IMP _Nonnull method_getImplementation(Method _Nonnull m);
OBJC_EXPORT const char *_Nullable method_getTypeEncoding(Method _Nonnull m);
OBJC_EXPORT unsigned int method_getNumberOfArguments(Method _Nonnull m);
OBJC_EXPORT char *_Nonnull method_copyReturnType(Method _Nonnull m);
OBJC_EXPORT char *_Nullable method_copyArgumentType(Method _Nonnull m, unsigned int index);
OBJC_EXPORT void method_getReturnType(Method _Nonnull m, char *_Nonnull dst, size_t dst_len);
OBJC_EXPORT void method_getArgumentType(Method _Nonnull m, unsigned int index, char *_Nullable dst, size_t dst_len);
OBJC_EXPORT struct objc_method_description *_Nonnull method_getDescription(Method _Nonnull m);
OBJC_EXPORT IMP _Nonnull method_setImplementation(Method _Nonnull m, IMP _Nonnull imp);
OBJC_EXPORT void method_exchangeImplementations(Method _Nonnull m1, Method _Nonnull m2);

/* Ivars and properties */
OBJC_EXPORT const char *_Nullable ivar_getName(Ivar _Nonnull v);
OBJC_EXPORT const char *_Nullable ivar_getTypeEncoding(Ivar _Nonnull v);
OBJC_EXPORT ptrdiff_t ivar_getOffset(Ivar _Nonnull v);
OBJC_EXPORT const char *_Nonnull property_getName(objc_property_t _Nonnull property);
OBJC_EXPORT const char *_Nullable property_getAttributes(objc_property_t _Nonnull property);
OBJC_EXPORT objc_property_attribute_t *_Nullable property_copyAttributeList(objc_property_t _Nonnull property, unsigned int *_Nullable outCount);
OBJC_EXPORT char *_Nullable property_copyAttributeValue(objc_property_t _Nonnull property, const char *_Nonnull attributeName);

/* Protocols */
OBJC_EXPORT Protocol *_Nullable objc_getProtocol(const char *_Nonnull name);
OBJC_EXPORT Protocol *__unsafe_unretained _Nonnull *_Nullable objc_copyProtocolList(unsigned int *_Nullable outCount);
OBJC_EXPORT BOOL protocol_conformsToProtocol(Protocol *_Nullable proto, Protocol *_Nullable other);
OBJC_EXPORT BOOL protocol_isEqual(Protocol *_Nullable proto, Protocol *_Nullable other);
OBJC_EXPORT const char *_Nonnull protocol_getName(Protocol *_Nonnull proto);
OBJC_EXPORT struct objc_method_description protocol_getMethodDescription(Protocol *_Nonnull proto, SEL _Nonnull aSel, BOOL isRequiredMethod, BOOL isInstanceMethod);
OBJC_EXPORT struct objc_method_description *_Nullable protocol_copyMethodDescriptionList(Protocol *_Nonnull proto, BOOL isRequiredMethod, BOOL isInstanceMethod, unsigned int *_Nullable outCount);
OBJC_EXPORT objc_property_t _Nonnull *_Nullable protocol_copyPropertyList(Protocol *_Nonnull proto, unsigned int *_Nullable outCount);
OBJC_EXPORT Protocol *__unsafe_unretained _Nonnull *_Nullable protocol_copyProtocolList(Protocol *_Nonnull proto, unsigned int *_Nullable outCount);

/* Images, selectors, associated objects, blocks as IMPs */
OBJC_EXPORT const char *_Nullable class_getImageName(Class _Nullable cls);
OBJC_EXPORT const char *_Nonnull *_Nullable objc_copyImageNames(unsigned int *_Nullable outCount);
OBJC_EXPORT const char *_Nonnull *_Nullable objc_copyClassNamesForImage(const char *_Nonnull image, unsigned int *_Nullable outCount);
OBJC_EXPORT BOOL sel_isEqual(SEL _Nonnull lhs, SEL _Nonnull rhs);
OBJC_EXPORT SEL _Nonnull sel_getUid(const char *_Nonnull str);
OBJC_EXPORT void objc_setAssociatedObject(id _Nonnull object, const void *_Nonnull key, id _Nullable value, objc_AssociationPolicy policy);
OBJC_EXPORT id _Nullable objc_getAssociatedObject(id _Nonnull object, const void *_Nonnull key);
OBJC_EXPORT void objc_removeAssociatedObjects(id _Nonnull object);
OBJC_EXPORT IMP _Nonnull imp_implementationWithBlock(id _Nonnull block);
OBJC_EXPORT id _Nullable imp_getBlock(IMP _Nonnull anImp);
OBJC_EXPORT BOOL imp_removeBlock(IMP _Nonnull anImp);
OBJC_EXPORT id _Nullable objc_loadWeak(id _Nullable *_Nonnull location);
OBJC_EXPORT id _Nullable objc_storeWeak(id _Nullable *_Nonnull location, id _Nullable obj);
OBJC_EXPORT void objc_enumerationMutation(id _Nonnull obj);
OBJC_EXPORT void objc_setEnumerationMutationHandler(void (*_Nullable handler)(id _Nonnull));

/* Hooks and image-load callbacks. */
typedef BOOL (*objc_hook_getClass)(const char * _Nonnull name, Class _Nullable * _Nonnull outClass);
#define OBJC_GETCLASSHOOK_DEFINED 1
OBJC_EXPORT void objc_setHook_getClass(objc_hook_getClass _Nonnull newValue,
                                       objc_hook_getClass _Nullable * _Nonnull outOldValue)
    OBJC_AVAILABLE(10.14.4, 12.2, 12.2, 5.2, 3.2);

struct mach_header;
typedef void (*objc_func_loadImage)(const struct mach_header * _Nonnull header);
#define OBJC_ADDLOADIMAGEFUNC_DEFINED 1
OBJC_EXPORT void objc_addLoadImageFunc(objc_func_loadImage _Nonnull func)
    OBJC_AVAILABLE(10.15, 13.0, 13.0, 6.0, 4.0);

OBJC_EXPORT Class _Nonnull class_setSuperclass(Class _Nonnull cls, Class _Nonnull newSuper)
    __attribute__((deprecated)) OBJC_AVAILABLE(10.5, 2.0, 9.0, 1.0, 2.0);
OBJC_EXPORT id _Nullable object_dispose(id _Nullable obj) OBJC_ARC_UNAVAILABLE;
OBJC_EXPORT id _Nullable objc_constructInstance(Class _Nullable cls, void * _Nullable bytes) OBJC_ARC_UNAVAILABLE;
OBJC_EXPORT void * _Nullable objc_destructInstance(id _Nullable obj) OBJC_ARC_UNAVAILABLE;

/* Lets the Swift runtime realize the Objective-C side of a Swift class. */
OBJC_EXPORT Class _Nullable _objc_realizeClassFromSwift(Class _Nullable cls, void * _Nullable previously)
    OBJC_AVAILABLE(10.15, 13.0, 13.0, 6.0, 4.0);

typedef BOOL (*objc_hook_getImageName)(Class _Nonnull cls, const char * _Nullable * _Nonnull outImageName);
#define OBJC_SETHOOK_GETIMAGENAME_DEFINED 1
OBJC_EXPORT void objc_setHook_getImageName(objc_hook_getImageName _Nonnull newValue,
                                           objc_hook_getImageName _Nullable * _Nonnull outOldValue)
    OBJC_AVAILABLE(10.14, 12.0, 12.0, 5.0, 3.0);

typedef const char * _Nullable (*objc_hook_lazyClassNamer)(_Nonnull Class cls);
#define OBJC_SETHOOK_LAZYCLASSNAMER_DEFINED 1
OBJC_EXPORT void objc_setHook_lazyClassNamer(_Nonnull objc_hook_lazyClassNamer newValue,
                                             _Nonnull objc_hook_lazyClassNamer * _Nonnull oldOutValue)
    OBJC_AVAILABLE(11.0, 14.0, 14.0, 7.0, 5.0);
#endif
