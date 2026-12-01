#import <Foundation/NSObjCRuntime.h>
#include <CoreGraphics/CGGeometry.h>
typedef struct _NSRange { NSUInteger location; NSUInteger length; } NSRange;
NS_INLINE NSRange NSMakeRange(NSUInteger loc, NSUInteger len) { NSRange r; r.location = loc; r.length = len; return r; }
