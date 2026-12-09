/* cerise: Audio Session Services, the C audio session interface of
 * iPhone OS 2 to 6 (deprecated in iOS 7 for AVAudioSession). A subset:
 * initializing and activating the session, categories, properties and
 * their listeners, and interruptions.
 *
 * Written from Apple's public Audio Session Services documentation
 * (developer.apple.com/documentation/audiotoolbox/audio-session-services).
 */
#ifndef __CERISE_AUDIOSESSION__
#define __CERISE_AUDIOSESSION__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <CoreFoundation/CoreFoundation.h>
#include <os/availability.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
#define CERISE_AUDIOSESSION_DEPRECATED API_DEPRECATED("Use AVAudioSession.", ios(2.0, 7.0))
typedef UInt32 AudioSessionPropertyID;
typedef void (*AudioSessionInterruptionListener)(void *inClientData, UInt32 inInterruptionState);
typedef void (*AudioSessionPropertyListener)(void *inClientData, AudioSessionPropertyID inID, UInt32 inDataSize, const void *inData);
enum {
	kAudioSessionNoError = 0,
	kAudioSessionNotInitialized = '!ini',
	kAudioSessionAlreadyInitialized = 'init',
	kAudioSessionInitializationError = 'ini?',
	kAudioSessionUnsupportedPropertyError = 'pty?',
	kAudioSessionBadPropertySizeError = '!siz',
	kAudioSessionNotActiveError = '!act',
	kAudioServicesNoHardwareError = 'nohw',
	kAudioSessionNoCategorySet = '?cat',
	kAudioSessionIncompatibleCategory = '!cat',
	kAudioSessionUnspecifiedError = 'what',
};
enum {
	kAudioSessionBeginInterruption = 1,
	kAudioSessionEndInterruption = 0,
};
enum {
	kAudioSessionCategory_AmbientSound = 'ambi',
	kAudioSessionCategory_SoloAmbientSound = 'solo',
	kAudioSessionCategory_MediaPlayback = 'medi',
	kAudioSessionCategory_RecordAudio = 'reca',
	kAudioSessionCategory_PlayAndRecord = 'plar',
	kAudioSessionCategory_AudioProcessing = 'proc',
};
enum {
	kAudioSessionProperty_PreferredHardwareSampleRate = 'hwsr',
	kAudioSessionProperty_PreferredHardwareIOBufferDuration = 'iobd',
	kAudioSessionProperty_AudioCategory = 'acat',
	kAudioSessionProperty_AudioRouteChange = 'roch',
	kAudioSessionProperty_CurrentHardwareSampleRate = 'chsr',
	kAudioSessionProperty_CurrentHardwareInputNumberChannels = 'chic',
	kAudioSessionProperty_CurrentHardwareOutputNumberChannels = 'choc',
	kAudioSessionProperty_CurrentHardwareOutputVolume = 'chov',
	kAudioSessionProperty_CurrentHardwareInputLatency = 'cilt',
	kAudioSessionProperty_CurrentHardwareOutputLatency = 'colt',
	kAudioSessionProperty_CurrentHardwareIOBufferDuration = 'chbd',
	kAudioSessionProperty_OtherAudioIsPlaying = 'othr',
	kAudioSessionProperty_AudioInputAvailable = 'aiav',
	kAudioSessionProperty_ServerDied = 'died',
	kAudioSessionProperty_OverrideAudioRoute = 'ovrd',
	kAudioSessionProperty_OverrideCategoryMixWithOthers = 'cmix',
	kAudioSessionProperty_OverrideCategoryDefaultToSpeaker = 'cspk',
	kAudioSessionProperty_OverrideCategoryEnableBluetoothInput = 'cblu',
};
enum {
	kAudioSessionOverrideAudioRoute_None = 0,
	kAudioSessionOverrideAudioRoute_Speaker = 'spkr',
};
extern OSStatus AudioSessionInitialize(CFRunLoopRef inRunLoop, CFStringRef inRunLoopMode, AudioSessionInterruptionListener inInterruptionListener, void *inClientData) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionSetActive(Boolean active) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionGetProperty(AudioSessionPropertyID inID, UInt32 *ioDataSize, void *outData) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionSetProperty(AudioSessionPropertyID inID, UInt32 inDataSize, const void *inData) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionGetPropertySize(AudioSessionPropertyID inID, UInt32 *outDataSize) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionAddPropertyListener(AudioSessionPropertyID inID, AudioSessionPropertyListener inProc, void *inClientData) CERISE_AUDIOSESSION_DEPRECATED;
extern OSStatus AudioSessionRemovePropertyListenerWithUserData(AudioSessionPropertyID inID, AudioSessionPropertyListener inProc, void *inClientData) CERISE_AUDIOSESSION_DEPRECATED;
#undef CERISE_AUDIOSESSION_DEPRECATED
__END_DECLS
#endif
