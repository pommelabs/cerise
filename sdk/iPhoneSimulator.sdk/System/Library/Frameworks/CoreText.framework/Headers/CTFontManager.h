/* cerise: CTFontManager. A subset: listing the installed font families. */
#ifndef __CERISE_CTFONTMANAGER__
#define __CERISE_CTFONTMANAGER__
#include <CoreText/CTDefines.h>
CF_ASSUME_NONNULL_BEGIN
CT_EXPORT CFArrayRef CTFontManagerCopyAvailableFontFamilyNames(void) CF_RETURNS_RETAINED;
CF_ASSUME_NONNULL_END
#endif
