/* cerise: UITextInputTraits. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UITextInputPasswordRules;
typedef NS_ENUM(NSInteger, UITextAutocapitalizationType) {
    UITextAutocapitalizationTypeNone = 0,
    UITextAutocapitalizationTypeWords = 1,
    UITextAutocapitalizationTypeSentences = 2,
    UITextAutocapitalizationTypeAllCharacters = 3,
};
typedef NS_ENUM(NSInteger, UITextAutocorrectionType) {
    UITextAutocorrectionTypeDefault = 0,
    UITextAutocorrectionTypeNo = 1,
    UITextAutocorrectionTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UITextSpellCheckingType) {
    UITextSpellCheckingTypeDefault = 0,
    UITextSpellCheckingTypeNo = 1,
    UITextSpellCheckingTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UITextSmartQuotesType) {
    UITextSmartQuotesTypeDefault = 0,
    UITextSmartQuotesTypeNo = 1,
    UITextSmartQuotesTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UITextSmartDashesType) {
    UITextSmartDashesTypeDefault = 0,
    UITextSmartDashesTypeNo = 1,
    UITextSmartDashesTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UITextSmartInsertDeleteType) {
    UITextSmartInsertDeleteTypeDefault = 0,
    UITextSmartInsertDeleteTypeNo = 1,
    UITextSmartInsertDeleteTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UITextInlinePredictionType) {
    UITextInlinePredictionTypeDefault = 0,
    UITextInlinePredictionTypeNo = 1,
    UITextInlinePredictionTypeYes = 2,
};
typedef NS_ENUM(NSInteger, UIKeyboardType) {
    UIKeyboardTypeDefault = 0,
    UIKeyboardTypeASCIICapable = 1,
    UIKeyboardTypeAlphabet = 1,
    UIKeyboardTypeNumbersAndPunctuation = 2,
    UIKeyboardTypeURL = 3,
    UIKeyboardTypeNumberPad = 4,
    UIKeyboardTypePhonePad = 5,
    UIKeyboardTypeNamePhonePad = 6,
    UIKeyboardTypeEmailAddress = 7,
    UIKeyboardTypeDecimalPad = 8,
    UIKeyboardTypeTwitter = 9,
    UIKeyboardTypeWebSearch = 10,
    UIKeyboardTypeASCIICapableNumberPad = 11,
};
typedef NS_ENUM(NSInteger, UIKeyboardAppearance) {
    UIKeyboardAppearanceDefault = 0,
    UIKeyboardAppearanceAlert = 1,
    UIKeyboardAppearanceDark = 1,
    UIKeyboardAppearanceLight = 2,
};
typedef NS_ENUM(NSInteger, UIReturnKeyType) {
    UIReturnKeyDefault = 0,
    UIReturnKeyGo = 1,
    UIReturnKeyGoogle = 2,
    UIReturnKeyJoin = 3,
    UIReturnKeyNext = 4,
    UIReturnKeyRoute = 5,
    UIReturnKeySearch = 6,
    UIReturnKeySend = 7,
    UIReturnKeyYahoo = 8,
    UIReturnKeyDone = 9,
    UIReturnKeyEmergencyCall = 10,
    UIReturnKeyContinue = 11,
};
typedef NSString *UITextContentType NS_TYPED_ENUM;
typedef NS_ENUM(NSInteger, UIWritingToolsBehavior) {
    UIWritingToolsBehaviorNone = -1,
    UIWritingToolsBehaviorDefault = 0,
    UIWritingToolsBehaviorComplete = 1,
    UIWritingToolsBehaviorLimited = 2,
};
@protocol UITextInputTraits <NSObject>
@optional
@property (nonatomic) UITextAutocapitalizationType autocapitalizationType;
@property (nonatomic) UITextAutocorrectionType autocorrectionType;
@property (nonatomic) UITextSpellCheckingType spellCheckingType;
@property (nonatomic) UITextSmartQuotesType smartQuotesType;
@property (nonatomic) UITextSmartDashesType smartDashesType;
@property (nonatomic) UITextSmartInsertDeleteType smartInsertDeleteType;
@property (nonatomic) UITextInlinePredictionType inlinePredictionType;
@property (nonatomic) UIKeyboardType keyboardType;
@property (nonatomic) UIKeyboardAppearance keyboardAppearance;
@property (nonatomic) UIReturnKeyType returnKeyType;
@property (nonatomic) BOOL enablesReturnKeyAutomatically;
@property (nonatomic, getter=isSecureTextEntry) BOOL secureTextEntry;
@property (null_unspecified, nonatomic, copy) UITextContentType textContentType;
@property (nullable, nonatomic, copy) UITextInputPasswordRules *passwordRules;
@property (nonatomic) UIWritingToolsBehavior writingToolsBehavior;
@end
UIKIT_EXTERN UITextContentType const UITextContentTypeName;
UIKIT_EXTERN UITextContentType const UITextContentTypeNamePrefix;
UIKIT_EXTERN UITextContentType const UITextContentTypeGivenName;
UIKIT_EXTERN UITextContentType const UITextContentTypeMiddleName;
UIKIT_EXTERN UITextContentType const UITextContentTypeFamilyName;
UIKIT_EXTERN UITextContentType const UITextContentTypeNameSuffix;
UIKIT_EXTERN UITextContentType const UITextContentTypeNickname;
UIKIT_EXTERN UITextContentType const UITextContentTypeJobTitle;
UIKIT_EXTERN UITextContentType const UITextContentTypeOrganizationName;
UIKIT_EXTERN UITextContentType const UITextContentTypeLocation;
UIKIT_EXTERN UITextContentType const UITextContentTypeFullStreetAddress;
UIKIT_EXTERN UITextContentType const UITextContentTypeStreetAddressLine1;
UIKIT_EXTERN UITextContentType const UITextContentTypeStreetAddressLine2;
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressCity;
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressState;
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressCityAndState;
UIKIT_EXTERN UITextContentType const UITextContentTypeSublocality;
UIKIT_EXTERN UITextContentType const UITextContentTypeCountryName;
UIKIT_EXTERN UITextContentType const UITextContentTypePostalCode;
UIKIT_EXTERN UITextContentType const UITextContentTypeTelephoneNumber;
UIKIT_EXTERN UITextContentType const UITextContentTypeEmailAddress;
UIKIT_EXTERN UITextContentType const UITextContentTypeURL;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardNumber;
UIKIT_EXTERN UITextContentType const UITextContentTypeUsername;
UIKIT_EXTERN UITextContentType const UITextContentTypePassword;
UIKIT_EXTERN UITextContentType const UITextContentTypeNewPassword;
UIKIT_EXTERN UITextContentType const UITextContentTypeOneTimeCode;
UIKIT_EXTERN UITextContentType const UITextContentTypeShipmentTrackingNumber;
UIKIT_EXTERN UITextContentType const UITextContentTypeFlightNumber;
UIKIT_EXTERN UITextContentType const UITextContentTypeDateTime;
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdate;
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateDay;
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateMonth;
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateYear;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardSecurityCode;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardName;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardGivenName;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardMiddleName;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardFamilyName;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpiration;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpirationMonth;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpirationYear;
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardType;
UIKIT_EXTERN UITextContentType const UITextContentTypeCellularEID;
UIKIT_EXTERN UITextContentType const UITextContentTypeCellularIMEI;
NS_ASSUME_NONNULL_END
