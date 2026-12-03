// Uses the UserNotifications, CoreMedia and CoreVideo surface that
// Flutter.framework's public headers name, and the UIKit notification classes
// it still mentions.
#import <UIKit/UIKit.h>
#import <UserNotifications/UserNotifications.h>
#import <CoreMedia/CoreMedia.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

@interface NotificationHandler : NSObject <UNUserNotificationCenterDelegate>
@end

@implementation NotificationHandler
- (void)userNotificationCenter:(UNUserNotificationCenter *)center
       willPresentNotification:(UNNotification *)notification
         withCompletionHandler:(void (^)(UNNotificationPresentationOptions))completionHandler {
  completionHandler(UNNotificationPresentationOptionBanner | UNNotificationPresentationOptionSound);
}
- (void)userNotificationCenter:(UNUserNotificationCenter *)center
didReceiveNotificationResponse:(UNNotificationResponse *)response
         withCompletionHandler:(void (^)(void))completionHandler {
  if ([response.actionIdentifier isEqualToString:UNNotificationDefaultActionIdentifier]) {
    NSLog(@"opened from a notification delivered at %@", response.notification.date);
  }
  completionHandler();
}
@end

void HelloRegisterNotifications(NotificationHandler *handler) {
  UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];
  center.delegate = handler;
  [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert | UNAuthorizationOptionBadge
                        completionHandler:^(BOOL granted, NSError *error) {
                          NSLog(@"notifications granted: %d", granted);
                        }];
  UILocalNotification *legacy = [[UILocalNotification alloc] init];
  legacy.soundName = UILocalNotificationDefaultSoundName;
  UIUserNotificationSettings *settings =
      [UIUserNotificationSettings settingsForTypes:UIUserNotificationTypeAlert categories:nil];
  NSLog(@"%@ %lu", legacy, (unsigned long)settings.types);
}

double HelloPixelBufferArea(CVPixelBufferRef buffer, CMTime at) {
  if (CVPixelBufferGetPixelFormatType(buffer) != kCVPixelFormatType_32BGRA) {
    return 0;
  }
  CVPixelBufferLockBaseAddress(buffer, kCVPixelBufferLock_ReadOnly);
  double area = (double)CVPixelBufferGetWidth(buffer) * (double)CVPixelBufferGetHeight(buffer);
  CVPixelBufferUnlockBaseAddress(buffer, kCVPixelBufferLock_ReadOnly);
  return area + CMTimeGetSeconds(CMTimeAdd(at, kCMTimeZero));
}

// A document picker for movies and folders, as VLC's opens one.
UIDocumentPickerViewController *HelloMoviePicker(void) {
  UTType *mp4 = [UTType typeWithFilenameExtension:@"mp4"];
  if (![mp4 conformsToType:UTTypeMovie]) {
    NSLog(@"%@ is not a %@", mp4.identifier, UTTypeMovie.identifier);
  }
  return [[UIDocumentPickerViewController alloc] initForOpeningContentTypes:@[ UTTypeMovie, UTTypeFolder ]
                                                                     asCopy:NO];
}
