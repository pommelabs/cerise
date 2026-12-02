// Uses os_log, os_signpost and CoreMotion the way React Native libraries
// (react-native-worklets and react-native-reanimated) do.
#import <Foundation/Foundation.h>
#import <CoreMotion/CoreMotion.h>
#include <os/trace_base.h>
#include <os/log.h>
#include <os/signpost.h>

static os_log_t HelloLog(void) {
  static os_log_t log;
  if (!log) {
    log = os_log_create("dev.pommelabs.hello", OS_LOG_CATEGORY_POINTS_OF_INTEREST);
  }
  return log;
}

void HelloTrace(const char *name) {
#if OS_LOG_TARGET_HAS_10_15_FEATURES
  os_log_t log = HelloLog();
  if (os_signpost_enabled(log)) {
    os_signpost_id_t spid = os_signpost_id_make_with_pointer(log, name);
    os_signpost_interval_begin(log, spid, "Hello", "%s", name);
    os_signpost_interval_end(log, spid, "Hello");
    os_signpost_event_emit(log, os_signpost_id_generate(log), "Tick");
  }
#endif
  os_log(OS_LOG_DEFAULT, "tracing %{public}s", name);
  os_log_error(HelloLog(), "error %d", 42);
}

CMMotionManager *HelloStartMotion(void (^report)(double, double, double)) {
  CMMotionManager *manager = [[CMMotionManager alloc] init];
  if (!manager.isDeviceMotionAvailable) {
    return nil;
  }
  manager.deviceMotionUpdateInterval = 1.0 / 60;
  [manager startDeviceMotionUpdatesUsingReferenceFrame:CMAttitudeReferenceFrameXArbitraryZVertical
                                               toQueue:[NSOperationQueue mainQueue]
                                           withHandler:^(CMDeviceMotion *motion, NSError *error) {
    if (error != nil) {
      return;
    }
    CMQuaternion q = motion.attitude.quaternion;
    report(q.x + motion.gravity.x, q.y + motion.rotationRate.y, motion.timestamp);
  }];
  [manager startAccelerometerUpdatesToQueue:[NSOperationQueue mainQueue]
                                withHandler:^(CMAccelerometerData *data, NSError *error) {
    report(data.acceleration.x, data.acceleration.y, data.acceleration.z);
  }];
  return manager;
}

// Option sets take 0, and nil converts to any pointer, as in Apple's SDK.
id HelloParse(NSData *data) {
  return [NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
}
