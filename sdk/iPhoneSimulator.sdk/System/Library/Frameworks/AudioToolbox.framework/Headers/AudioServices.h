/* cerise: system sound services. A subset: playing system sounds. */
#ifndef __CERISE_AUDIOSERVICES__
#define __CERISE_AUDIOSERVICES__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
typedef UInt32 SystemSoundID;
enum {
	kSystemSoundID_Vibrate = 0x00000FFF,
};
extern void AudioServicesPlaySystemSound(SystemSoundID inSystemSoundID);
extern void AudioServicesPlayAlertSound(SystemSoundID inSystemSoundID);
__END_DECLS
#endif
