/* cerise: CoreAudioTypes, the data types Core Audio APIs share. Header
 * only, as on iOS. A subset: stream formats, packet descriptions, buffers
 * and time stamps.
 *
 * Written from Apple's public Core Audio Types documentation
 * (developer.apple.com/documentation/coreaudiotypes).
 */
#ifndef __CERISE_COREAUDIOTYPES__
#define __CERISE_COREAUDIOTYPES__
#include <MacTypes.h>
#include <stdint.h>
typedef UInt32 AudioFormatID;
typedef UInt32 AudioFormatFlags;
struct AudioStreamBasicDescription {
	Float64 mSampleRate;
	AudioFormatID mFormatID;
	AudioFormatFlags mFormatFlags;
	UInt32 mBytesPerPacket;
	UInt32 mFramesPerPacket;
	UInt32 mBytesPerFrame;
	UInt32 mChannelsPerFrame;
	UInt32 mBitsPerChannel;
	UInt32 mReserved;
};
typedef struct AudioStreamBasicDescription AudioStreamBasicDescription;
enum {
	kAudioFormatLinearPCM = 'lpcm',
	kAudioFormatAppleIMA4 = 'ima4',
	kAudioFormatMPEG4AAC = 'aac ',
	kAudioFormatULaw = 'ulaw',
	kAudioFormatALaw = 'alaw',
	kAudioFormatMPEGLayer3 = '.mp3',
	kAudioFormatAppleLossless = 'alac',
	kAudioFormatiLBC = 'ilbc',
	kAudioFormatAMR = 'samr',
	kAudioFormatFlagIsFloat = (1U << 0),
	kAudioFormatFlagIsBigEndian = (1U << 1),
	kAudioFormatFlagIsSignedInteger = (1U << 2),
	kAudioFormatFlagIsPacked = (1U << 3),
	kAudioFormatFlagIsNonInterleaved = (1U << 5),
	kLinearPCMFormatFlagIsFloat = kAudioFormatFlagIsFloat,
	kLinearPCMFormatFlagIsBigEndian = kAudioFormatFlagIsBigEndian,
	kLinearPCMFormatFlagIsSignedInteger = kAudioFormatFlagIsSignedInteger,
	kLinearPCMFormatFlagIsPacked = kAudioFormatFlagIsPacked,
	kLinearPCMFormatFlagIsNonInterleaved = kAudioFormatFlagIsNonInterleaved,
};
struct AudioStreamPacketDescription {
	SInt64 mStartOffset;
	UInt32 mVariableFramesInPacket;
	UInt32 mDataByteSize;
};
typedef struct AudioStreamPacketDescription AudioStreamPacketDescription;
struct AudioBuffer {
	UInt32 mNumberChannels;
	UInt32 mDataByteSize;
	void *mData;
};
typedef struct AudioBuffer AudioBuffer;
struct AudioBufferList {
	UInt32 mNumberBuffers;
	AudioBuffer mBuffers[1];
};
typedef struct AudioBufferList AudioBufferList;
struct SMPTETime {
	SInt16 mSubframes;
	SInt16 mSubframeDivisor;
	UInt32 mCounter;
	UInt32 mType;
	UInt32 mFlags;
	SInt16 mHours;
	SInt16 mMinutes;
	SInt16 mSeconds;
	SInt16 mFrames;
};
typedef struct SMPTETime SMPTETime;
struct AudioTimeStamp {
	Float64 mSampleTime;
	UInt64 mHostTime;
	Float64 mRateScalar;
	UInt64 mWordClockTime;
	SMPTETime mSMPTETime;
	UInt32 mFlags;
	UInt32 mReserved;
};
typedef struct AudioTimeStamp AudioTimeStamp;
#endif
