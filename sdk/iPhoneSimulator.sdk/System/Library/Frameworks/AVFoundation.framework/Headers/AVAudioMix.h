/* cerise: AVAudioMix, the audio mixing parameters for an asset's tracks.
   Declared so APIs that pass one along can be used; no parameters yet.
   Written from developer.apple.com/documentation/avfoundation/avaudiomix. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface AVAudioMix : NSObject <NSCopying, NSMutableCopying>
@end
API_AVAILABLE(ios(4.0))
@interface AVMutableAudioMix : AVAudioMix
+ (instancetype)audioMix;
@end
NS_ASSUME_NONNULL_END
