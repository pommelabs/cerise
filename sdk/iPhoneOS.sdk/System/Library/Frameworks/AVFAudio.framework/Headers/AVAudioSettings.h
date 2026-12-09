/* cerise: the keys of the settings dictionaries that describe audio
 * formats for recording, playing and converting audio.
 *
 * Written from Apple's public AVFAudio documentation
 * (developer.apple.com/documentation/avfaudio/audio-settings).
 */
#import <AVFAudio/AVAudioTypes.h>
NS_ASSUME_NONNULL_BEGIN
AVF_EXPORT NSString *const AVFormatIDKey;
AVF_EXPORT NSString *const AVSampleRateKey;
AVF_EXPORT NSString *const AVNumberOfChannelsKey;
AVF_EXPORT NSString *const AVLinearPCMBitDepthKey;
AVF_EXPORT NSString *const AVLinearPCMIsBigEndianKey;
AVF_EXPORT NSString *const AVLinearPCMIsFloatKey;
AVF_EXPORT NSString *const AVLinearPCMIsNonInterleaved API_AVAILABLE(ios(4.0));
AVF_EXPORT NSString *const AVEncoderAudioQualityKey;
AVF_EXPORT NSString *const AVEncoderBitRateKey;
AVF_EXPORT NSString *const AVEncoderBitRatePerChannelKey API_AVAILABLE(ios(4.0));
AVF_EXPORT NSString *const AVEncoderBitDepthHintKey;
AVF_EXPORT NSString *const AVSampleRateConverterAudioQualityKey;
typedef NS_ENUM(NSInteger, AVAudioQuality) {
	AVAudioQualityMin = 0,
	AVAudioQualityLow = 0x20,
	AVAudioQualityMedium = 0x40,
	AVAudioQualityHigh = 0x60,
	AVAudioQualityMax = 0x7F,
};
NS_ASSUME_NONNULL_END
