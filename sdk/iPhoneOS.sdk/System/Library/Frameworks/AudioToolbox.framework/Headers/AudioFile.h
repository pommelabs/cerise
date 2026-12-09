/* cerise: Audio File Services, for reading and writing audio files. A
 * subset: creating and opening files by URL, reading and writing bytes
 * and packets, and file properties.
 *
 * Written from Apple's public Audio File Services documentation
 * (developer.apple.com/documentation/audiotoolbox/audio-file-services).
 */
#ifndef __CERISE_AUDIOFILE__
#define __CERISE_AUDIOFILE__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <CoreFoundation/CoreFoundation.h>
#include <os/availability.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
typedef UInt32 AudioFileTypeID;
typedef UInt32 AudioFilePropertyID;
typedef struct OpaqueAudioFileID *AudioFileID;
enum {
	kAudioFileAIFFType = 'AIFF',
	kAudioFileAIFCType = 'AIFC',
	kAudioFileWAVEType = 'WAVE',
	kAudioFileSoundDesigner2Type = 'Sd2f',
	kAudioFileNextType = 'NeXT',
	kAudioFileMP3Type = 'MPG3',
	kAudioFileMP2Type = 'MPG2',
	kAudioFileMP1Type = 'MPG1',
	kAudioFileAC3Type = 'ac-3',
	kAudioFileAAC_ADTSType = 'adts',
	kAudioFileMPEG4Type = 'mp4f',
	kAudioFileM4AType = 'm4af',
	kAudioFileCAFType = 'caff',
	kAudioFile3GPType = '3gpp',
	kAudioFile3GP2Type = '3gp2',
	kAudioFileAMRType = 'amrf',
};
enum {
	kAudioFileUnspecifiedError = 'wht?',
	kAudioFileUnsupportedFileTypeError = 'typ?',
	kAudioFileUnsupportedDataFormatError = 'fmt?',
	kAudioFileUnsupportedPropertyError = 'pty?',
	kAudioFileBadPropertySizeError = '!siz',
	kAudioFilePermissionsError = 'prm?',
	kAudioFileNotOptimizedError = 'optm',
	kAudioFileInvalidChunkError = 'chk?',
	kAudioFileDoesNotAllow64BitDataSizeError = 'off?',
	kAudioFileInvalidPacketOffsetError = 'pck?',
	kAudioFileInvalidFileError = 'dta?',
	kAudioFileOperationNotSupportedError = 0x6F703F3F,
	kAudioFileNotOpenError = -38,
	kAudioFileEndOfFileError = -39,
	kAudioFilePositionError = -40,
	kAudioFileFileNotFoundError = -43,
};
typedef CF_OPTIONS(UInt32, AudioFileFlags) {
	kAudioFileFlags_EraseFile = 1,
	kAudioFileFlags_DontPageAlignAudioData = 2,
};
typedef CF_ENUM(SInt8, AudioFilePermissions) {
	kAudioFileReadPermission = 0x01,
	kAudioFileWritePermission = 0x02,
	kAudioFileReadWritePermission = 0x03,
};
enum {
	kAudioFilePropertyFileFormat = 'ffmt',
	kAudioFilePropertyDataFormat = 'dfmt',
	kAudioFilePropertyIsOptimized = 'optm',
	kAudioFilePropertyMagicCookieData = 'mgic',
	kAudioFilePropertyAudioDataByteCount = 'bcnt',
	kAudioFilePropertyAudioDataPacketCount = 'pcnt',
	kAudioFilePropertyMaximumPacketSize = 'psze',
	kAudioFilePropertyDataOffset = 'doff',
	kAudioFilePropertyChannelLayout = 'cmap',
	kAudioFilePropertyInfoDictionary = 'info',
	kAudioFilePropertyPacketSizeUpperBound = 'pkub',
	kAudioFilePropertyEstimatedDuration = 'edur',
	kAudioFilePropertyBitRate = 'brat',
};
extern OSStatus AudioFileCreateWithURL(CFURLRef inFileRef, AudioFileTypeID inFileType, const AudioStreamBasicDescription *inFormat, AudioFileFlags inFlags, AudioFileID *outAudioFile);
extern OSStatus AudioFileOpenURL(CFURLRef inFileRef, AudioFilePermissions inPermissions, AudioFileTypeID inFileTypeHint, AudioFileID *outAudioFile);
extern OSStatus AudioFileClose(AudioFileID inAudioFile);
extern OSStatus AudioFileOptimize(AudioFileID inAudioFile);
extern OSStatus AudioFileReadBytes(AudioFileID inAudioFile, Boolean inUseCache, SInt64 inStartingByte, UInt32 *ioNumBytes, void *outBuffer);
extern OSStatus AudioFileWriteBytes(AudioFileID inAudioFile, Boolean inUseCache, SInt64 inStartingByte, UInt32 *ioNumBytes, const void *inBuffer);
extern OSStatus AudioFileReadPackets(AudioFileID inAudioFile, Boolean inUseCache, UInt32 *outNumBytes, AudioStreamPacketDescription *outPacketDescriptions, SInt64 inStartingPacket, UInt32 *ioNumPackets, void *outBuffer) API_DEPRECATED_WITH_REPLACEMENT("AudioFileReadPacketData", ios(2.0, 8.0));
extern OSStatus AudioFileReadPacketData(AudioFileID inAudioFile, Boolean inUseCache, UInt32 *ioNumBytes, AudioStreamPacketDescription *outPacketDescriptions, SInt64 inStartingPacket, UInt32 *ioNumPackets, void *outBuffer);
extern OSStatus AudioFileWritePackets(AudioFileID inAudioFile, Boolean inUseCache, UInt32 inNumBytes, const AudioStreamPacketDescription *inPacketDescriptions, SInt64 inStartingPacket, UInt32 *ioNumPackets, const void *inBuffer);
extern OSStatus AudioFileGetPropertyInfo(AudioFileID inAudioFile, AudioFilePropertyID inPropertyID, UInt32 *outDataSize, UInt32 *isWritable);
extern OSStatus AudioFileGetProperty(AudioFileID inAudioFile, AudioFilePropertyID inPropertyID, UInt32 *ioDataSize, void *outPropertyData);
extern OSStatus AudioFileSetProperty(AudioFileID inAudioFile, AudioFilePropertyID inPropertyID, UInt32 inDataSize, const void *inPropertyData);
__END_DECLS
#endif
