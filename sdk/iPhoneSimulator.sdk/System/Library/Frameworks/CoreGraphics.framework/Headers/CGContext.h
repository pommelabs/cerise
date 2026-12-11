/* cerise: CGContext. */
#ifndef __CERISE_CGCONTEXT__
#define __CERISE_CGCONTEXT__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGAffineTransform.h>
#include <CoreGraphics/CGColor.h>
#include <CoreGraphics/CGColorSpace.h>
#include <CoreGraphics/CGFont.h>
#include <CoreGraphics/CGGradient.h>
#include <CoreGraphics/CGImage.h>
#include <CoreGraphics/CGPath.h>
#include <CoreGraphics/CGPattern.h>
#include <CoreGraphics/CGPDFPage.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGContext *CGContextRef;
typedef CF_ENUM(int, CGPathDrawingMode) {
    kCGPathFill = 0,
    kCGPathEOFill = 1,
    kCGPathStroke = 2,
    kCGPathFillStroke = 3,
    kCGPathEOFillStroke = 4,
};
typedef CF_ENUM(int, CGTextDrawingMode) {
    kCGTextFill = 0,
    kCGTextStroke = 1,
    kCGTextFillStroke = 2,
    kCGTextInvisible = 3,
    kCGTextFillClip = 4,
    kCGTextStrokeClip = 5,
    kCGTextFillStrokeClip = 6,
    kCGTextClip = 7,
};
typedef CF_ENUM(int, CGInterpolationQuality) {
    kCGInterpolationDefault = 0,
    kCGInterpolationNone = 1,
    kCGInterpolationLow = 2,
    kCGInterpolationMedium = 4,
    kCGInterpolationHigh = 3,
};
typedef CF_ENUM(int, CGBlendMode) {
    kCGBlendModeNormal = 0,
    kCGBlendModeMultiply = 1,
    kCGBlendModeScreen = 2,
    kCGBlendModeOverlay = 3,
    kCGBlendModeDarken = 4,
    kCGBlendModeLighten = 5,
    kCGBlendModeColorDodge = 6,
    kCGBlendModeColorBurn = 7,
    kCGBlendModeSoftLight = 8,
    kCGBlendModeHardLight = 9,
    kCGBlendModeDifference = 10,
    kCGBlendModeExclusion = 11,
    kCGBlendModeHue = 12,
    kCGBlendModeSaturation = 13,
    kCGBlendModeColor = 14,
    kCGBlendModeLuminosity = 15,
    kCGBlendModeClear = 16,
    kCGBlendModeCopy = 17,
    kCGBlendModeSourceIn = 18,
    kCGBlendModeSourceOut = 19,
    kCGBlendModeSourceAtop = 20,
    kCGBlendModeDestinationOver = 21,
    kCGBlendModeDestinationIn = 22,
    kCGBlendModeDestinationOut = 23,
    kCGBlendModeDestinationAtop = 24,
    kCGBlendModeXOR = 25,
    kCGBlendModePlusDarker = 26,
    kCGBlendModePlusLighter = 27,
};
CG_EXTERN CFTypeID CGContextGetTypeID(void);
CG_EXTERN void CGContextSaveGState(CGContextRef _Nullable c);
CG_EXTERN void CGContextRestoreGState(CGContextRef _Nullable c);
CG_EXTERN void CGContextScaleCTM(CGContextRef _Nullable c, CGFloat sx, CGFloat sy);
CG_EXTERN void CGContextTranslateCTM(CGContextRef _Nullable c, CGFloat tx, CGFloat ty);
CG_EXTERN void CGContextRotateCTM(CGContextRef _Nullable c, CGFloat angle);
CG_EXTERN void CGContextConcatCTM(CGContextRef _Nullable c, CGAffineTransform transform);
CG_EXTERN CGAffineTransform CGContextGetCTM(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetLineWidth(CGContextRef _Nullable c, CGFloat width);
CG_EXTERN void CGContextSetLineCap(CGContextRef _Nullable c, CGLineCap cap);
CG_EXTERN void CGContextSetLineJoin(CGContextRef _Nullable c, CGLineJoin join);
CG_EXTERN void CGContextSetMiterLimit(CGContextRef _Nullable c, CGFloat limit);
CG_EXTERN void CGContextSetLineDash(CGContextRef _Nullable c, CGFloat phase, const CGFloat * _Nullable lengths, size_t count);
CG_EXTERN void CGContextSetFlatness(CGContextRef _Nullable c, CGFloat flatness);
CG_EXTERN void CGContextSetAlpha(CGContextRef _Nullable c, CGFloat alpha);
CG_EXTERN void CGContextSetBlendMode(CGContextRef _Nullable c, CGBlendMode mode);
CG_EXTERN void CGContextBeginPath(CGContextRef _Nullable c);
CG_EXTERN void CGContextMoveToPoint(CGContextRef _Nullable c, CGFloat x, CGFloat y);
CG_EXTERN void CGContextAddLineToPoint(CGContextRef _Nullable c, CGFloat x, CGFloat y);
CG_EXTERN void CGContextAddCurveToPoint(CGContextRef _Nullable c, CGFloat cp1x, CGFloat cp1y, CGFloat cp2x, CGFloat cp2y, CGFloat x, CGFloat y);
CG_EXTERN void CGContextAddQuadCurveToPoint(CGContextRef _Nullable c, CGFloat cpx, CGFloat cpy, CGFloat x, CGFloat y);
CG_EXTERN void CGContextClosePath(CGContextRef _Nullable c);
CG_EXTERN void CGContextAddRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextAddRects(CGContextRef _Nullable c, const CGRect * _Nullable rects, size_t count);
CG_EXTERN void CGContextAddLines(CGContextRef _Nullable c, const CGPoint * _Nullable points, size_t count);
CG_EXTERN void CGContextAddEllipseInRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextAddArc(CGContextRef _Nullable c, CGFloat x, CGFloat y, CGFloat radius, CGFloat startAngle, CGFloat endAngle, int clockwise);
CG_EXTERN void CGContextAddArcToPoint(CGContextRef _Nullable c, CGFloat x1, CGFloat y1, CGFloat x2, CGFloat y2, CGFloat radius);
CG_EXTERN void CGContextAddPath(CGContextRef _Nullable c, CGPathRef _Nullable path);
CG_EXTERN void CGContextReplacePathWithStrokedPath(CGContextRef _Nullable c);
CG_EXTERN bool CGContextIsPathEmpty(CGContextRef _Nullable c);
CG_EXTERN CGPoint CGContextGetPathCurrentPoint(CGContextRef _Nullable c);
CG_EXTERN CGRect CGContextGetPathBoundingBox(CGContextRef _Nullable c);
CG_EXTERN CGPathRef _Nullable CGContextCopyPath(CGContextRef _Nullable c);
CG_EXTERN bool CGContextPathContainsPoint(CGContextRef _Nullable c, CGPoint point, CGPathDrawingMode mode);
CG_EXTERN void CGContextDrawPath(CGContextRef _Nullable c, CGPathDrawingMode mode);
CG_EXTERN void CGContextFillPath(CGContextRef _Nullable c);
CG_EXTERN void CGContextEOFillPath(CGContextRef _Nullable c);
CG_EXTERN void CGContextStrokePath(CGContextRef _Nullable c);
CG_EXTERN void CGContextFillRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextFillRects(CGContextRef _Nullable c, const CGRect * _Nullable rects, size_t count);
CG_EXTERN void CGContextStrokeRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextStrokeRectWithWidth(CGContextRef _Nullable c, CGRect rect, CGFloat width);
CG_EXTERN void CGContextClearRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextFillEllipseInRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextStrokeEllipseInRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextStrokeLineSegments(CGContextRef _Nullable c, const CGPoint * _Nullable points, size_t count);
CG_EXTERN void CGContextClip(CGContextRef _Nullable c);
CG_EXTERN void CGContextEOClip(CGContextRef _Nullable c);
CG_EXTERN void CGContextResetClip(CGContextRef c);
CG_EXTERN void CGContextClipToMask(CGContextRef _Nullable c, CGRect rect, CGImageRef _Nullable mask);
CG_EXTERN CGRect CGContextGetClipBoundingBox(CGContextRef _Nullable c);
CG_EXTERN void CGContextClipToRect(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN void CGContextClipToRects(CGContextRef _Nullable c, const CGRect * rects, size_t count);
CG_EXTERN void CGContextSetFillColorWithColor(CGContextRef _Nullable c, CGColorRef _Nullable color);
CG_EXTERN void CGContextSetStrokeColorWithColor(CGContextRef _Nullable c, CGColorRef _Nullable color);
CG_EXTERN void CGContextSetFillColorSpace(CGContextRef _Nullable c, CGColorSpaceRef _Nullable space);
CG_EXTERN void CGContextSetStrokeColorSpace(CGContextRef _Nullable c, CGColorSpaceRef _Nullable space);
CG_EXTERN void CGContextSetFillColor(CGContextRef _Nullable c, const CGFloat * _Nullable components);
CG_EXTERN void CGContextSetStrokeColor(CGContextRef _Nullable c, const CGFloat * _Nullable components);
CG_EXTERN void CGContextSetGrayFillColor(CGContextRef _Nullable c, CGFloat gray, CGFloat alpha);
CG_EXTERN void CGContextSetGrayStrokeColor(CGContextRef _Nullable c, CGFloat gray, CGFloat alpha);
CG_EXTERN void CGContextSetRGBFillColor(CGContextRef _Nullable c, CGFloat red, CGFloat green, CGFloat blue, CGFloat alpha);
CG_EXTERN void CGContextSetRGBStrokeColor(CGContextRef _Nullable c, CGFloat red, CGFloat green, CGFloat blue, CGFloat alpha);
CG_EXTERN void CGContextSetRenderingIntent(CGContextRef _Nullable c, CGColorRenderingIntent intent);
CG_EXTERN void CGContextBeginPage(CGContextRef _Nullable c, const CGRect * _Nullable mediaBox);
CG_EXTERN void CGContextEndPage(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetFillPattern(CGContextRef _Nullable c, CGPatternRef _Nullable pattern, const CGFloat * _Nullable components);
CG_EXTERN void CGContextSetStrokePattern(CGContextRef _Nullable c, CGPatternRef _Nullable pattern, const CGFloat * _Nullable components);
CG_EXTERN void CGContextSetPatternPhase(CGContextRef _Nullable c, CGSize phase);
CG_EXTERN void CGContextDrawPDFPage(CGContextRef _Nullable c, CGPDFPageRef _Nullable page);
CG_EXTERN void CGContextDrawImage(CGContextRef _Nullable c, CGRect rect, CGImageRef _Nullable image);
CG_EXTERN void CGContextDrawTiledImage(CGContextRef _Nullable c, CGRect rect, CGImageRef _Nullable image);
CG_EXTERN CGInterpolationQuality CGContextGetInterpolationQuality(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetInterpolationQuality(CGContextRef _Nullable c, CGInterpolationQuality quality);
CG_EXTERN void CGContextSetShadowWithColor(CGContextRef _Nullable c, CGSize offset, CGFloat blur, CGColorRef _Nullable color);
CG_EXTERN void CGContextSetShadow(CGContextRef _Nullable c, CGSize offset, CGFloat blur);
CG_EXTERN void CGContextDrawLinearGradient(CGContextRef _Nullable c, CGGradientRef _Nullable gradient, CGPoint startPoint, CGPoint endPoint, CGGradientDrawingOptions options);
CG_EXTERN void CGContextDrawRadialGradient(CGContextRef _Nullable c, CGGradientRef _Nullable gradient, CGPoint startCenter, CGFloat startRadius, CGPoint endCenter, CGFloat endRadius, CGGradientDrawingOptions options);
CG_EXTERN void CGContextSetCharacterSpacing(CGContextRef _Nullable c, CGFloat spacing);
CG_EXTERN void CGContextSetTextPosition(CGContextRef _Nullable c, CGFloat x, CGFloat y);
CG_EXTERN CGPoint CGContextGetTextPosition(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetTextMatrix(CGContextRef _Nullable c, CGAffineTransform t);
CG_EXTERN CGAffineTransform CGContextGetTextMatrix(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetTextDrawingMode(CGContextRef _Nullable c, CGTextDrawingMode mode);
CG_EXTERN void CGContextSetFont(CGContextRef _Nullable c, CGFontRef _Nullable font);
/* Text drawing by font name and C string, before Core Text: deprecated in
   iOS 7 and still exported. */
typedef CF_ENUM(int32_t, CGTextEncoding) {
    kCGEncodingFontSpecific = 0,
    kCGEncodingMacRoman = 1,
} API_DEPRECATED("Use Core Text", ios(2.0, 7.0));
CG_EXTERN void CGContextSelectFont(CGContextRef _Nullable c, const char * _Nullable name, CGFloat size, CGTextEncoding textEncoding) API_DEPRECATED("Use Core Text", ios(2.0, 7.0));
CG_EXTERN void CGContextShowText(CGContextRef _Nullable c, const char * _Nullable string, size_t length) API_DEPRECATED("Use Core Text", ios(2.0, 7.0));
CG_EXTERN void CGContextShowTextAtPoint(CGContextRef _Nullable c, CGFloat x, CGFloat y, const char * _Nullable string, size_t length) API_DEPRECATED("Use Core Text", ios(2.0, 7.0));
CG_EXTERN void CGContextSetFontSize(CGContextRef _Nullable c, CGFloat size);
CG_EXTERN void CGContextShowGlyphsAtPositions(CGContextRef _Nullable c, const CGGlyph * _Nullable glyphs, const CGPoint * _Nullable Lpositions, size_t count);
CG_EXTERN void CGContextFlush(CGContextRef _Nullable c);
CG_EXTERN void CGContextSynchronize(CGContextRef _Nullable c);
CG_EXTERN void CGContextSetShouldAntialias(CGContextRef _Nullable c, bool shouldAntialias);
CG_EXTERN void CGContextSetAllowsAntialiasing(CGContextRef _Nullable c, bool allowsAntialiasing);
CG_EXTERN void CGContextSetShouldSmoothFonts(CGContextRef _Nullable c, bool shouldSmoothFonts);
CG_EXTERN void CGContextSetAllowsFontSmoothing(CGContextRef _Nullable c, bool allowsFontSmoothing);
CG_EXTERN void CGContextSetShouldSubpixelPositionFonts(CGContextRef _Nullable c, bool shouldSubpixelPositionFonts);
CG_EXTERN void CGContextSetAllowsFontSubpixelPositioning(CGContextRef _Nullable c, bool allowsFontSubpixelPositioning);
CG_EXTERN void CGContextSetShouldSubpixelQuantizeFonts(CGContextRef _Nullable c, bool shouldSubpixelQuantizeFonts);
CG_EXTERN void CGContextSetAllowsFontSubpixelQuantization(CGContextRef _Nullable c, bool allowsFontSubpixelQuantization);
CG_EXTERN void CGContextSetShouldSmoothFonts(CGContextRef _Nullable c, bool shouldSmoothFonts);
CG_EXTERN void CGContextSetAllowsFontSmoothing(CGContextRef _Nullable c, bool allowsFontSmoothing);
CG_EXTERN void CGContextBeginTransparencyLayer(CGContextRef _Nullable c, CFDictionaryRef _Nullable auxiliaryInfo);
CG_EXTERN void CGContextBeginTransparencyLayerWithRect(CGContextRef _Nullable c, CGRect rect, CFDictionaryRef _Nullable auxInfo);
CG_EXTERN void CGContextEndTransparencyLayer(CGContextRef _Nullable c);
CG_EXTERN CGAffineTransform CGContextGetUserSpaceToDeviceSpaceTransform(CGContextRef _Nullable c);
CG_EXTERN CGPoint CGContextConvertPointToDeviceSpace(CGContextRef _Nullable c, CGPoint point);
CG_EXTERN CGPoint CGContextConvertPointToUserSpace(CGContextRef _Nullable c, CGPoint point);
CG_EXTERN CGRect CGContextConvertRectToDeviceSpace(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN CGRect CGContextConvertRectToUserSpace(CGContextRef _Nullable c, CGRect rect);
CG_EXTERN CGContextRef _Nullable CGContextRetain(CGContextRef _Nullable c);
CG_EXTERN void CGContextRelease(CGContextRef _Nullable c);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
