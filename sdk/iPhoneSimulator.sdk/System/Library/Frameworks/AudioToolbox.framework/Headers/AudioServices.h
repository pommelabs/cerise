/* cerise: system sound services. A subset: registering, playing and
 * disposing of system sounds, their completion callbacks and properties.
 *
 * Written from Apple's public System Sound Services documentation
 * (developer.apple.com/documentation/audiotoolbox/system-sound-services).
 */
#ifndef __CERISE_AUDIOSERVICES__
#define __CERISE_AUDIOSERVICES__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <CoreFoundation/CoreFoundation.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
typedef UInt32 SystemSoundID;
typedef UInt32 AudioServicesPropertyID;
typedef void (*AudioServicesSystemSoundCompletionProc)(SystemSoundID ssID, void *clientData);
enum {
	kSystemSoundID_Vibrate = 0x00000FFF,
};
enum {
	kAudioServicesPropertyIsUISound = 'isui',
	kAudioServicesPropertyCompletePlaybackIfAppDies = 'ifdi',
};
extern OSStatus AudioServicesCreateSystemSoundID(CFURLRef inFileURL, SystemSoundID *outSystemSoundID);
extern OSStatus AudioServicesDisposeSystemSoundID(SystemSoundID inSystemSoundID);
extern void AudioServicesPlaySystemSound(SystemSoundID inSystemSoundID);
extern void AudioServicesPlayAlertSound(SystemSoundID inSystemSoundID);
extern OSStatus AudioServicesAddSystemSoundCompletion(SystemSoundID inSystemSoundID, CFRunLoopRef inRunLoop, CFStringRef inRunLoopMode, AudioServicesSystemSoundCompletionProc inCompletionRoutine, void *inClientData);
extern void AudioServicesRemoveSystemSoundCompletion(SystemSoundID inSystemSoundID);
extern OSStatus AudioServicesGetPropertyInfo(AudioServicesPropertyID inPropertyID, UInt32 inSpecifierSize, const void *inSpecifier, UInt32 *outPropertyDataSize, Boolean *outWritable);
extern OSStatus AudioServicesGetProperty(AudioServicesPropertyID inPropertyID, UInt32 inSpecifierSize, const void *inSpecifier, UInt32 *ioPropertyDataSize, void *outPropertyData);
extern OSStatus AudioServicesSetProperty(AudioServicesPropertyID inPropertyID, UInt32 inSpecifierSize, const void *inSpecifier, UInt32 inPropertyDataSize, const void *inPropertyData);
__END_DECLS
#endif
