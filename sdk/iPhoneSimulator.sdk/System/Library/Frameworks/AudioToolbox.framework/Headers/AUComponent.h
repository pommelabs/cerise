/* cerise: audio units: properties, initialization and rendering. */
#ifndef __CERISE_AUCOMPONENT__
#define __CERISE_AUCOMPONENT__
#include <AudioToolbox/AudioComponent.h>
__BEGIN_DECLS
typedef AudioComponentInstance AudioUnit;
typedef UInt32 AudioUnitPropertyID;
typedef UInt32 AudioUnitScope;
typedef UInt32 AudioUnitElement;
typedef UInt32 AudioUnitRenderActionFlags;
typedef UInt32 AudioUnitParameterID;
typedef Float32 AudioUnitParameterValue;
typedef void (*AudioUnitPropertyListenerProc)(void *inRefCon, AudioUnit inUnit, AudioUnitPropertyID inID,
                                              AudioUnitScope inScope, AudioUnitElement inElement);
typedef OSStatus (*AURenderCallback)(void *inRefCon, AudioUnitRenderActionFlags *ioActionFlags,
                                     const AudioTimeStamp *inTimeStamp, UInt32 inBusNumber,
                                     UInt32 inNumberFrames, AudioBufferList *_Nullable ioData);
typedef struct AURenderCallbackStruct {
	AURenderCallback _Nullable inputProc;
	void *_Nullable inputProcRefCon;
} AURenderCallbackStruct;
enum {
	kAudioUnitType_Output = 'auou',
	kAudioUnitSubType_RemoteIO = 'rioc',
	kAudioUnitSubType_VoiceProcessingIO = 'vpio',
	kAudioUnitManufacturer_Apple = 'appl',
	kAudioUnitScope_Global = 0,
	kAudioUnitScope_Input = 1,
	kAudioUnitScope_Output = 2,
	kAudioUnitProperty_StreamFormat = 8,
	kAudioUnitProperty_SetRenderCallback = 23,
	kAudioUnitProperty_MaximumFramesPerSlice = 14,
	kAudioOutputUnitProperty_EnableIO = 2003,
	kAudioOutputUnitProperty_SetInputCallback = 2005,
};
extern OSStatus AudioUnitInitialize(AudioUnit inUnit);
extern OSStatus AudioUnitUninitialize(AudioUnit inUnit);
extern OSStatus AudioUnitGetPropertyInfo(AudioUnit inUnit, AudioUnitPropertyID inID, AudioUnitScope inScope, AudioUnitElement inElement, UInt32 *_Nullable outDataSize, Boolean *_Nullable outWritable);
extern OSStatus AudioUnitGetProperty(AudioUnit inUnit, AudioUnitPropertyID inID, AudioUnitScope inScope, AudioUnitElement inElement, void *outData, UInt32 *ioDataSize);
extern OSStatus AudioUnitSetProperty(AudioUnit inUnit, AudioUnitPropertyID inID, AudioUnitScope inScope, AudioUnitElement inElement, const void *_Nullable inData, UInt32 inDataSize);
extern OSStatus AudioUnitRender(AudioUnit inUnit, AudioUnitRenderActionFlags *_Nullable ioActionFlags, const AudioTimeStamp *inTimeStamp, UInt32 inOutputBusNumber, UInt32 inNumberFrames, AudioBufferList *ioData);
extern OSStatus AudioUnitAddPropertyListener(AudioUnit inUnit, AudioUnitPropertyID inID, AudioUnitPropertyListenerProc inProc, void *_Nullable inProcUserData);
extern OSStatus AudioUnitRemovePropertyListenerWithUserData(AudioUnit inUnit, AudioUnitPropertyID inID, AudioUnitPropertyListenerProc inProc, void *_Nullable inProcUserData);
extern OSStatus AudioUnitGetParameter(AudioUnit inUnit, AudioUnitParameterID inID, AudioUnitScope inScope, AudioUnitElement inElement, AudioUnitParameterValue *outValue);
extern OSStatus AudioUnitSetParameter(AudioUnit inUnit, AudioUnitParameterID inID, AudioUnitScope inScope, AudioUnitElement inElement, AudioUnitParameterValue inValue, UInt32 inBufferOffsetInFrames);
extern OSStatus AudioUnitReset(AudioUnit inUnit, AudioUnitScope inScope, AudioUnitElement inElement);
__END_DECLS
#endif
