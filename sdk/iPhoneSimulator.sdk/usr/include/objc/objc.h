/* cerise: Objective-C base types. */
#ifndef _CERISE_OBJC_OBJC_H_
#define _CERISE_OBJC_OBJC_H_
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <objc/objc-api.h>

typedef struct objc_class *Class;
struct objc_object { Class _Nonnull isa; };
#ifndef __OBJC__
typedef struct objc_object *id;
#endif
typedef struct objc_selector *SEL;
typedef id _Nullable (*IMP)(id _Nonnull, SEL _Nonnull, ...);

typedef bool BOOL;
#if __has_feature(objc_bool)
#define YES __objc_yes
#define NO __objc_no
#else
#define YES ((BOOL)1)
#define NO ((BOOL)0)
#endif
#ifndef nil
#ifdef __cplusplus
#define nil __null
#else
#define nil ((id)0)
#endif
#endif
#ifndef Nil
#ifdef __cplusplus
#define Nil __null
#else
#define Nil ((Class)0)
#endif
#endif

#if !defined(__OBJC__) && !defined(__unsafe_unretained)
#define __unsafe_unretained
#endif
#define NS_RETURNS_RETAINED __attribute__((ns_returns_retained))

OBJC_EXPORT const char * _Nonnull sel_getName(SEL _Nonnull sel);
OBJC_EXPORT SEL _Nonnull sel_registerName(const char * _Nonnull str);
OBJC_EXPORT const char * _Nonnull object_getClassName(id _Nullable obj);
#endif
