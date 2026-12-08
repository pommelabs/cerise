// An iOS 10-era Objective-C app (no scenes), built for armv7 to check that
// cerise's headers have 32-bit sizes and its stubs export what 32-bit code
// links against.
#import <UIKit/UIKit.h>
#import "AppDelegate.h"

int main(int argc, char *argv[]) {
  @autoreleasepool {
    return UIApplicationMain(argc, argv, nil, NSStringFromClass([AppDelegate class]));
  }
}
