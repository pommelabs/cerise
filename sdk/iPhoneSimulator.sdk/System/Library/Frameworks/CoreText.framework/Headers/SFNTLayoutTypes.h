/* cerise: CoreText/SFNTLayoutTypes.h, a subset: the AAT font features and
   selectors code passes to kCTFontFeatureTypeIdentifierKey and
   kCTFontFeatureSelectorIdentifierKey. Values from Apple's Font Feature
   Registry (developer.apple.com/fonts/TrueType-Reference-Manual/RM09/AppendixF.html). */
#ifndef _CERISE_SFNTLAYOUTTYPES_H_
#define _CERISE_SFNTLAYOUTTYPES_H_

/* Feature types. */
enum {
	kNumberSpacingType = 6,
	kNumberCaseType = 21,
	kLowerCaseType = 37,
	kUpperCaseType = 38
};

/* Number Spacing selectors. */
enum {
	kMonospacedNumbersSelector = 0,
	kProportionalNumbersSelector = 1
};

/* Number Case selectors: old-style (lower case) or lining (upper case). */
enum {
	kLowerCaseNumbersSelector = 0,
	kUpperCaseNumbersSelector = 1
};

/* Lower Case selectors. */
enum {
	kLowerCaseSmallCapsSelector = 1
};

#endif
