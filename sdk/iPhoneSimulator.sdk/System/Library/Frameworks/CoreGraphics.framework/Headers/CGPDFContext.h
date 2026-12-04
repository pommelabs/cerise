/* cerise: CGPDFContext, a context that writes PDF.
   Written from developer.apple.com/documentation/coregraphics/cgcontext
   (PDF context functions). */
#ifndef __CERISE_CGPDFCONTEXT__
#define __CERISE_CGPDFCONTEXT__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGContext.h>
#include <CoreGraphics/CGDataConsumer.h>
#include <CoreFoundation/CFDictionary.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
CG_EXTERN CGContextRef _Nullable CGPDFContextCreate(CGDataConsumerRef _Nullable consumer, const CGRect * _Nullable mediaBox, CFDictionaryRef _Nullable auxiliaryInfo);
CG_EXTERN CGContextRef _Nullable CGPDFContextCreateWithURL(CFURLRef _Nullable url, const CGRect * _Nullable mediaBox, CFDictionaryRef _Nullable auxiliaryInfo);
CG_EXTERN void CGPDFContextClose(CGContextRef _Nullable context);
CG_EXTERN void CGPDFContextBeginPage(CGContextRef _Nullable context, CFDictionaryRef _Nullable pageInfo);
CG_EXTERN void CGPDFContextEndPage(CGContextRef _Nullable context);
CG_EXTERN const CFStringRef kCGPDFContextMediaBox;
CG_EXTERN const CFStringRef kCGPDFContextTitle;
CG_EXTERN const CFStringRef kCGPDFContextAuthor;
CG_EXTERN const CFStringRef kCGPDFContextCreator;
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
