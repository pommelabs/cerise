/* cerise: AVAudioConverter. Written from Apple's public AVFAudio
 * documentation. */
#import <AVFAudio/AVAudioBuffer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, AVAudioConverterInputStatus) {
    AVAudioConverterInputStatus_HaveData = 0,
    AVAudioConverterInputStatus_NoDataNow = 1,
    AVAudioConverterInputStatus_EndOfStream = 2,
} API_AVAILABLE(ios(9.0));
typedef NS_ENUM(NSInteger, AVAudioConverterOutputStatus) {
    AVAudioConverterOutputStatus_HaveData = 0,
    AVAudioConverterOutputStatus_InputRanDry = 1,
    AVAudioConverterOutputStatus_EndOfStream = 2,
    AVAudioConverterOutputStatus_Error = 3,
} API_AVAILABLE(ios(9.0));
typedef AVAudioBuffer * _Nullable (^AVAudioConverterInputBlock)(AVAudioPacketCount inNumberOfPackets, AVAudioConverterInputStatus *outStatus) API_AVAILABLE(ios(9.0));
API_AVAILABLE(ios(9.0))
@interface AVAudioConverter : NSObject
- (nullable instancetype)initFromFormat:(AVAudioFormat *)fromFormat toFormat:(AVAudioFormat *)toFormat;
- (void)reset;
@property (nonatomic, readonly) AVAudioFormat *inputFormat;
@property (nonatomic, readonly) AVAudioFormat *outputFormat;
@property (nonatomic, retain, nullable) NSArray<NSNumber *> *channelMap;
@property (nonatomic) BOOL downmix;
@property (nonatomic) BOOL dither;
@property (nonatomic, retain, nullable) NSString *sampleRateConverterQuality;
@property (nonatomic, retain, nullable) NSString *sampleRateConverterAlgorithm;
- (BOOL)convertToBuffer:(AVAudioPCMBuffer *)outputBuffer fromBuffer:(const AVAudioPCMBuffer *)inputBuffer error:(NSError **)outError;
- (AVAudioConverterOutputStatus)convertToBuffer:(AVAudioBuffer *)outputBuffer error:(NSError **)outError withInputFromBlock:(NS_NOESCAPE AVAudioConverterInputBlock)inputBlock;
@end
NS_ASSUME_NONNULL_END
