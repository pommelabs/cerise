/* cerise: Audio Converter Services, for converting between audio data
 * formats. A subset: creating and disposing of a converter, its
 * properties, and converting a buffer of linear PCM.
 *
 * Written from Apple's public Audio Converter Services documentation
 * (developer.apple.com/documentation/audiotoolbox/audio-converter-services).
 */
#ifndef __CERISE_AUDIOCONVERTER__
#define __CERISE_AUDIOCONVERTER__
#include <CoreAudioTypes/CoreAudioTypes.h>
#include <sys/cdefs.h>
__BEGIN_DECLS
typedef struct OpaqueAudioConverter *AudioConverterRef;
typedef UInt32 AudioConverterPropertyID;
enum {
	kAudioConverterPropertyMinimumInputBufferSize = 'mibs',
	kAudioConverterPropertyMinimumOutputBufferSize = 'mobs',
	kAudioConverterPropertyMaximumInputPacketSize = 'xips',
	kAudioConverterPropertyMaximumOutputPacketSize = 'xops',
	kAudioConverterPropertyCalculateInputBufferSize = 'cibs',
	kAudioConverterPropertyCalculateOutputBufferSize = 'cobs',
	kAudioConverterCurrentOutputStreamDescription = 'acod',
	kAudioConverterCurrentInputStreamDescription = 'acid',
	kAudioConverterEncodeBitRate = 'brat',
	kAudioConverterCompressionMagicCookie = 'cmgc',
	kAudioConverterDecompressionMagicCookie = 'dmgc',
};
extern OSStatus AudioConverterNew(const AudioStreamBasicDescription *inSourceFormat, const AudioStreamBasicDescription *inDestinationFormat, AudioConverterRef *outAudioConverter);
extern OSStatus AudioConverterDispose(AudioConverterRef inAudioConverter);
extern OSStatus AudioConverterReset(AudioConverterRef inAudioConverter);
extern OSStatus AudioConverterGetPropertyInfo(AudioConverterRef inAudioConverter, AudioConverterPropertyID inPropertyID, UInt32 *outSize, Boolean *outWritable);
extern OSStatus AudioConverterGetProperty(AudioConverterRef inAudioConverter, AudioConverterPropertyID inPropertyID, UInt32 *ioPropertyDataSize, void *outPropertyData);
extern OSStatus AudioConverterSetProperty(AudioConverterRef inAudioConverter, AudioConverterPropertyID inPropertyID, UInt32 inPropertyDataSize, const void *inPropertyData);
extern OSStatus AudioConverterConvertBuffer(AudioConverterRef inAudioConverter, UInt32 inInputDataSize, const void *inInputData, UInt32 *ioOutputDataSize, void *outOutputData);
__END_DECLS
#endif
