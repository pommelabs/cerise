// Uses what Godot's iOS plugins and similar game plugins call: Game Center
// (GameKit), in-app purchases (StoreKit), Sign in with Apple
// (AuthenticationServices), camera and photo library permissions
// (AVFoundation, Photos) and the image picker (UIKit); and what a game
// engine's renderer and input use (Metal, MetalFX, GameController).
#import <UIKit/UIKit.h>
#import <GameKit/GameKit.h>
#import <StoreKit/StoreKit.h>
#import <AuthenticationServices/AuthenticationServices.h>
#import <AVFoundation/AVFoundation.h>
#import <Photos/Photos.h>
#import <Metal/Metal.h>
#import <MetalFX/MetalFX.h>
#import <GameController/GameController.h>

@interface GameServices : NSObject <GKGameCenterControllerDelegate, SKProductsRequestDelegate,
                                    SKPaymentTransactionObserver, ASAuthorizationControllerDelegate,
                                    ASAuthorizationControllerPresentationContextProviding,
                                    UINavigationControllerDelegate, UIImagePickerControllerDelegate>
@property (nonatomic, strong) UIWindow *window;
@end

@implementation GameServices
- (void)signInToGameCenterFrom:(UIViewController *)root {
  __weak GKLocalPlayer *weakPlayer = GKLocalPlayer.local;
  GKLocalPlayer.local.authenticateHandler = ^(UIViewController *vc, NSError *error) {
    GKLocalPlayer *player = weakPlayer;
    if (vc) {
      [root presentViewController:vc animated:YES completion:nil];
    } else if (player.isAuthenticated) {
      NSLog(@"signed in as %@ (%@)", player.displayName, player.teamPlayerID);
      [GKLeaderboard submitScore:42 context:0 player:player leaderboardIDs:@[ @"taps" ]
               completionHandler:^(NSError *e) { NSLog(@"score: %@", e); }];
      GKAchievement *a = [[GKAchievement alloc] initWithIdentifier:@"first"];
      a.percentComplete = 100;
      a.showsCompletionBanner = YES;
      [GKAchievement reportAchievements:@[ a ] withCompletionHandler:nil];
    } else if (error.code == GKErrorCancelled) {
      NSLog(@"cancelled");
    }
  };
  GKGameCenterViewController *gc = [[GKGameCenterViewController alloc] initWithState:GKGameCenterViewControllerStateLeaderboards];
  gc.gameCenterDelegate = self;
  GKAccessPoint.shared.location = GKAccessPointLocationTopLeading;
}
- (void)gameCenterViewControllerDidFinish:(GKGameCenterViewController *)vc {
  [vc dismissViewControllerAnimated:YES completion:nil];
}

- (void)buy {
  if (![SKPaymentQueue canMakePayments]) return;
  [[SKPaymentQueue defaultQueue] addTransactionObserver:self];
  SKProductsRequest *r = [[SKProductsRequest alloc] initWithProductIdentifiers:[NSSet setWithObject:@"coins"]];
  r.delegate = self;
  [r start];
}
- (void)productsRequest:(SKProductsRequest *)request didReceiveResponse:(SKProductsResponse *)response {
  for (SKProduct *p in response.products) {
    NSNumberFormatter *f = [[NSNumberFormatter alloc] init];
    f.formatterBehavior = NSNumberFormatterBehavior10_4;
    f.numberStyle = NSNumberFormatterCurrencyStyle;
    f.locale = p.priceLocale;
    NSLog(@"%@: %@", p.localizedTitle, [f stringFromNumber:p.price]);
    [[SKPaymentQueue defaultQueue] addPayment:[SKPayment paymentWithProduct:p]];
  }
}
- (void)paymentQueue:(SKPaymentQueue *)queue updatedTransactions:(NSArray<SKPaymentTransaction *> *)transactions {
  for (SKPaymentTransaction *t in transactions) {
    if (t.transactionState == SKPaymentTransactionStatePurchased || t.transactionState == SKPaymentTransactionStateFailed) {
      [queue finishTransaction:t];
    }
  }
}

- (void)signInWithApple {
  ASAuthorizationAppleIDRequest *req = [[[ASAuthorizationAppleIDProvider alloc] init] createRequest];
  req.requestedScopes = @[ ASAuthorizationScopeFullName, ASAuthorizationScopeEmail ];
  ASAuthorizationController *c = [[ASAuthorizationController alloc] initWithAuthorizationRequests:@[ req ]];
  c.delegate = self;
  c.presentationContextProvider = self;
  [c performRequests];
}
- (void)authorizationController:(ASAuthorizationController *)controller didCompleteWithAuthorization:(ASAuthorization *)authorization {
  ASAuthorizationAppleIDCredential *cred = (ASAuthorizationAppleIDCredential *)authorization.credential;
  NSLog(@"%@ %@ %lu", cred.user, cred.email, (unsigned long)cred.identityToken.length);
}
- (ASPresentationAnchor)presentationAnchorForAuthorizationController:(ASAuthorizationController *)controller {
  return self.window;
}

- (void)pickPhotoFrom:(UIViewController *)root {
  if ([AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo] == AVAuthorizationStatusNotDetermined) {
    [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo completionHandler:^(BOOL granted) { NSLog(@"%d", granted); }];
  }
  AVCaptureDeviceDiscoverySession *s = [AVCaptureDeviceDiscoverySession
      discoverySessionWithDeviceTypes:@[ AVCaptureDeviceTypeBuiltInWideAngleCamera ]
                            mediaType:AVMediaTypeVideo
                             position:AVCaptureDevicePositionUnspecified];
  NSLog(@"%lu cameras", (unsigned long)s.devices.count);
  if ([PHPhotoLibrary authorizationStatus] == PHAuthorizationStatusNotDetermined) {
    [PHPhotoLibrary requestAuthorization:^(PHAuthorizationStatus st) { NSLog(@"%ld", (long)st); }];
  }
  UIImagePickerController *picker = [[UIImagePickerController alloc] init];
  picker.sourceType = UIImagePickerControllerSourceTypeCamera;
  picker.cameraDevice = UIImagePickerControllerCameraDeviceFront;
  picker.delegate = self;
  [root presentViewController:picker animated:YES completion:nil];
}
- (void)imagePickerController:(UIImagePickerController *)picker didFinishPickingMediaWithInfo:(NSDictionary<UIImagePickerControllerInfoKey, id> *)info {
  UIImage *image = info[UIImagePickerControllerOriginalImage];
  NSLog(@"%@", NSStringFromCGSize(image.size));
  [picker dismissViewControllerAnimated:YES completion:nil];
}
@end

GameServices *HelloGameServices(void) {
  return [[GameServices alloc] init];
}

// What a game engine's renderer and input code (Godot 4.6's, for one) use:
// render pass attachments, vertex descriptors, MetalFX upscaling and the
// Xbox controller profile.
BOOL GameRendererSetUp(void) {
  id<MTLDevice> device = MTLCreateSystemDefaultDevice();
  MTLRenderPassDescriptor *pass = [MTLRenderPassDescriptor renderPassDescriptor];
  pass.depthAttachment.clearDepth = 1.0;
  pass.stencilAttachment.clearStencil = 0;
  MTLVertexDescriptor *vertices = [MTLVertexDescriptor vertexDescriptor];
  [vertices reset];
  MTLFXSpatialScalerDescriptor *spatial = [[MTLFXSpatialScalerDescriptor alloc] init];
  spatial.inputWidth = 640;
  spatial.outputWidth = 1280;
  MTLFXTemporalScalerDescriptor *temporal = [[MTLFXTemporalScalerDescriptor alloc] init];
  temporal.autoExposureEnabled = YES;
  BOOL xbox = [GCController.controllers.firstObject.extendedGamepad isKindOfClass:[GCXboxGamepad class]];
  return device && [MTLFXSpatialScalerDescriptor supportsDevice:device] &&
         [MTLFXTemporalScalerDescriptor supportsDevice:device] && !xbox;
}
