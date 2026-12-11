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
NS_SWIFT_UI_ACTOR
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
UIKIT_EXTERN UITextContentType const UITextContentTypeName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeNamePrefix API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeGivenName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeMiddleName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeFamilyName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeNameSuffix API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeNickname API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeJobTitle API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeOrganizationName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeLocation API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeFullStreetAddress API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeStreetAddressLine1 API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeStreetAddressLine2 API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressCity API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressState API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeAddressCityAndState API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeSublocality API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCountryName API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypePostalCode API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeTelephoneNumber API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeEmailAddress API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeURL API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardNumber API_AVAILABLE(ios(10.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeUsername API_AVAILABLE(ios(11.0));
UIKIT_EXTERN UITextContentType const UITextContentTypePassword API_AVAILABLE(ios(11.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeNewPassword API_AVAILABLE(ios(12.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeOneTimeCode API_AVAILABLE(ios(12.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeShipmentTrackingNumber API_AVAILABLE(ios(15.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeFlightNumber API_AVAILABLE(ios(15.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeDateTime API_AVAILABLE(ios(15.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdate API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateDay API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateMonth API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeBirthdateYear API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardSecurityCode API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardName API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardGivenName API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardMiddleName API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardFamilyName API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpiration API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpirationMonth API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardExpirationYear API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCreditCardType API_AVAILABLE(ios(17.0));
UIKIT_EXTERN UITextContentType const UITextContentTypeCellularEID API_AVAILABLE(ios(17.4));
UIKIT_EXTERN UITextContentType const UITextContentTypeCellularIMEI API_AVAILABLE(ios(17.4));
NS_ASSUME_NONNULL_END
