/* cerise: starting and stopping output audio units. */
#ifndef __CERISE_AUDIOOUTPUTUNIT__
#define __CERISE_AUDIOOUTPUTUNIT__
#include <AudioToolbox/AUComponent.h>
__BEGIN_DECLS
extern OSStatus AudioOutputUnitStart(AudioUnit ci);
extern OSStatus AudioOutputUnitStop(AudioUnit ci);
__END_DECLS
#endif
