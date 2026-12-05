/* cerise: StoreKit umbrella. A subset of the Objective-C StoreKit API:
 * product requests, payments and the payment queue, transactions, receipt
 * refresh, the review prompt, ad network attribution and the error
 * domain. StoreKit 2 is Swift-only
 * and isn't here.
 *
 * Written from Apple's public StoreKit documentation
 * (developer.apple.com/documentation/storekit).
 */
#import <StoreKit/StoreKitDefines.h>
#import <StoreKit/SKError.h>
#import <StoreKit/SKRequest.h>
#import <StoreKit/SKProduct.h>
#import <StoreKit/SKProductsRequest.h>
#import <StoreKit/SKPayment.h>
#import <StoreKit/SKPaymentTransaction.h>
#import <StoreKit/SKPaymentQueue.h>
#import <StoreKit/SKReceiptRefreshRequest.h>
#import <StoreKit/SKStoreReviewController.h>
#import <StoreKit/SKAdNetwork.h>
