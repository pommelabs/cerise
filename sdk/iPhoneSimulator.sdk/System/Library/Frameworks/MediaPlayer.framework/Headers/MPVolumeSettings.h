/* cerise: the system volume alert of iPhone OS 3 (deprecated in iOS 11.3
 * for MPVolumeView).
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpvolumesettingsalertshow()).
 */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
#ifdef __cplusplus
extern "C" {
#endif
void MPVolumeSettingsAlertShow(void) API_DEPRECATED("Use MPVolumeView.", ios(3.0, 11.3));
void MPVolumeSettingsAlertHide(void) API_DEPRECATED("Use MPVolumeView.", ios(3.0, 11.3));
BOOL MPVolumeSettingsAlertIsVisible(void) API_DEPRECATED("Use MPVolumeView.", ios(3.0, 11.3));
#ifdef __cplusplus
}
#endif
NS_ASSUME_NONNULL_END
