/* cerise: AVFAudio's shared scalar types. Written from Apple's public
 * AVFAudio documentation. */
#import <Foundation/Foundation.h>
#import <CoreAudioTypes/CoreAudioTypes.h>
#ifndef AVF_EXPORT
#ifdef __cplusplus
#define AVF_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define AVF_EXPORT extern __attribute__((visibility("default")))
#endif
#endif
typedef int64_t AVAudioFramePosition;
typedef uint32_t AVAudioFrameCount;
typedef uint32_t AVAudioPacketCount;
typedef uint32_t AVAudioChannelCount;
typedef NSUInteger AVAudioNodeBus;
typedef void (^AVAudioNodeCompletionHandler)(void);
