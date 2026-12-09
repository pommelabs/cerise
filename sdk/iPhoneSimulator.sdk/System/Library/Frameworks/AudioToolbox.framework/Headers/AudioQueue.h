/* cerise: Audio Queue Services, for recording and playing audio in
 * buffers. A subset: creating input and output queues, buffers, starting
 * and stopping, parameters, properties (level metering among them) and
 * timelines.
 *
 * Written from Apple's public Audio Queue Services documentation
 * (developer.apple.com/documentation/audiotoolbox/audio-queue-services).
 */
#ifndef __CERISE_AUDIOQUEUE__
#define __CERISE_AUDIOQUEUE__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <CoreFoundation/CoreFoundation.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
typedef UInt32 AudioQueuePropertyID;
typedef UInt32 AudioQueueParameterID;
typedef Float32 AudioQueueParameterValue;
typedef struct OpaqueAudioQueue *AudioQueueRef;
typedef struct OpaqueAudioQueueTimeline *AudioQueueTimelineRef;
typedef struct AudioQueueBuffer {
	const UInt32 mAudioDataBytesCapacity;
	void *const mAudioData;
	UInt32 mAudioDataByteSize;
	void *mUserData;
	const UInt32 mPacketDescriptionCapacity;
	AudioStreamPacketDescription *const mPacketDescriptions;
	UInt32 mPacketDescriptionCount;
} AudioQueueBuffer;
typedef AudioQueueBuffer *AudioQueueBufferRef;
typedef struct AudioQueueParameterEvent {
	AudioQueueParameterID mID;
	AudioQueueParameterValue mValue;
} AudioQueueParameterEvent;
typedef struct AudioQueueLevelMeterState {
	Float32 mAveragePower;
	Float32 mPeakPower;
} AudioQueueLevelMeterState;
typedef void (*AudioQueueOutputCallback)(void *inUserData, AudioQueueRef inAQ, AudioQueueBufferRef inBuffer);
typedef void (*AudioQueueInputCallback)(void *inUserData, AudioQueueRef inAQ, AudioQueueBufferRef inBuffer, const AudioTimeStamp *inStartTime, UInt32 inNumberPacketDescriptions, const AudioStreamPacketDescription *inPacketDescs);
typedef void (*AudioQueuePropertyListenerProc)(void *inUserData, AudioQueueRef inAQ, AudioQueuePropertyID inID);
enum {
	kAudioQueueErr_InvalidBuffer = -66687,
	kAudioQueueErr_BufferEmpty = -66686,
	kAudioQueueErr_DisposalPending = -66685,
	kAudioQueueErr_InvalidProperty = -66684,
	kAudioQueueErr_InvalidPropertySize = -66683,
	kAudioQueueErr_InvalidParameter = -66682,
	kAudioQueueErr_CannotStart = -66681,
	kAudioQueueErr_InvalidDevice = -66680,
	kAudioQueueErr_BufferInQueue = -66679,
	kAudioQueueErr_InvalidRunState = -66678,
	kAudioQueueErr_InvalidQueueType = -66677,
	kAudioQueueErr_Permissions = -66676,
	kAudioQueueErr_InvalidPropertyValue = -66675,
	kAudioQueueErr_PrimeTimedOut = -66674,
	kAudioQueueErr_CodecNotFound = -66673,
	kAudioQueueErr_InvalidCodecAccess = -66672,
	kAudioQueueErr_QueueInvalidated = -66671,
	kAudioQueueErr_EnqueueDuringReset = -66632,
};
enum {
	kAudioQueueProperty_IsRunning = 'aqrn',
	kAudioQueueDeviceProperty_SampleRate = 'aqsr',
	kAudioQueueDeviceProperty_NumberChannels = 'aqdc',
	kAudioQueueProperty_MagicCookie = 'aqmc',
	kAudioQueueProperty_MaximumOutputPacketSize = 'xops',
	kAudioQueueProperty_StreamDescription = 'aqft',
	kAudioQueueProperty_ChannelLayout = 'aqcl',
	kAudioQueueProperty_EnableLevelMetering = 'aqme',
	kAudioQueueProperty_CurrentLevelMeter = 'aqmv',
	kAudioQueueProperty_CurrentLevelMeterDB = 'aqmd',
	kAudioQueueProperty_DecodeBufferSizeFrames = 'dcbf',
};
enum {
	kAudioQueueParam_Volume = 1,
};
extern OSStatus AudioQueueNewOutput(const AudioStreamBasicDescription *inFormat, AudioQueueOutputCallback inCallbackProc, void *inUserData, CFRunLoopRef inCallbackRunLoop, CFStringRef inCallbackRunLoopMode, UInt32 inFlags, AudioQueueRef *outAQ);
extern OSStatus AudioQueueNewInput(const AudioStreamBasicDescription *inFormat, AudioQueueInputCallback inCallbackProc, void *inUserData, CFRunLoopRef inCallbackRunLoop, CFStringRef inCallbackRunLoopMode, UInt32 inFlags, AudioQueueRef *outAQ);
extern OSStatus AudioQueueDispose(AudioQueueRef inAQ, Boolean inImmediate);
extern OSStatus AudioQueueAllocateBuffer(AudioQueueRef inAQ, UInt32 inBufferByteSize, AudioQueueBufferRef *outBuffer);
extern OSStatus AudioQueueAllocateBufferWithPacketDescriptions(AudioQueueRef inAQ, UInt32 inBufferByteSize, UInt32 inNumberPacketDescriptions, AudioQueueBufferRef *outBuffer);
extern OSStatus AudioQueueFreeBuffer(AudioQueueRef inAQ, AudioQueueBufferRef inBuffer);
extern OSStatus AudioQueueEnqueueBuffer(AudioQueueRef inAQ, AudioQueueBufferRef inBuffer, UInt32 inNumPacketDescs, const AudioStreamPacketDescription *inPacketDescs);
extern OSStatus AudioQueueStart(AudioQueueRef inAQ, const AudioTimeStamp *inStartTime);
extern OSStatus AudioQueuePrime(AudioQueueRef inAQ, UInt32 inNumberOfFramesToPrepare, UInt32 *outNumberOfFramesPrepared);
extern OSStatus AudioQueueStop(AudioQueueRef inAQ, Boolean inImmediate);
extern OSStatus AudioQueuePause(AudioQueueRef inAQ);
extern OSStatus AudioQueueFlush(AudioQueueRef inAQ);
extern OSStatus AudioQueueReset(AudioQueueRef inAQ);
extern OSStatus AudioQueueGetParameter(AudioQueueRef inAQ, AudioQueueParameterID inParamID, AudioQueueParameterValue *outValue);
extern OSStatus AudioQueueSetParameter(AudioQueueRef inAQ, AudioQueueParameterID inParamID, AudioQueueParameterValue inValue);
extern OSStatus AudioQueueGetProperty(AudioQueueRef inAQ, AudioQueuePropertyID inID, void *outData, UInt32 *ioDataSize);
extern OSStatus AudioQueueSetProperty(AudioQueueRef inAQ, AudioQueuePropertyID inID, const void *inData, UInt32 inDataSize);
extern OSStatus AudioQueueGetPropertySize(AudioQueueRef inAQ, AudioQueuePropertyID inID, UInt32 *outDataSize);
extern OSStatus AudioQueueAddPropertyListener(AudioQueueRef inAQ, AudioQueuePropertyID inID, AudioQueuePropertyListenerProc inProc, void *inUserData);
extern OSStatus AudioQueueRemovePropertyListener(AudioQueueRef inAQ, AudioQueuePropertyID inID, AudioQueuePropertyListenerProc inProc, void *inUserData);
extern OSStatus AudioQueueCreateTimeline(AudioQueueRef inAQ, AudioQueueTimelineRef *outTimeline);
extern OSStatus AudioQueueDisposeTimeline(AudioQueueRef inAQ, AudioQueueTimelineRef inTimeline);
extern OSStatus AudioQueueGetCurrentTime(AudioQueueRef inAQ, AudioQueueTimelineRef inTimeline, AudioTimeStamp *outTimeStamp, Boolean *outTimelineDiscontinuity);
__END_DECLS
#endif
