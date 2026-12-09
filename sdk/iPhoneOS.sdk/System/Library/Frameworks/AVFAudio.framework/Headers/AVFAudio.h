/* cerise: AVFAudio umbrella. A subset: the audio session, the app's audio
 * settings (AVAudioApplication), speech synthesis, the audio player and
 * recorder with their settings keys, and the audio engine (nodes, formats,
 * PCM buffers, times and the converter).
 *
 * Written from Apple's public AVFAudio documentation
 * (developer.apple.com/documentation/avfaudio).
 */
#import <AVFAudio/AVAudioSession.h>
#import <AVFAudio/AVAudioApplication.h>
#import <AVFAudio/AVSpeechSynthesis.h>
#import <AVFAudio/AVAudioTypes.h>
#import <AVFAudio/AVAudioFormat.h>
#import <AVFAudio/AVAudioBuffer.h>
#import <AVFAudio/AVAudioTime.h>
#import <AVFAudio/AVAudioNode.h>
#import <AVFAudio/AVAudioEngine.h>
#import <AVFAudio/AVAudioConverter.h>
#import <AVFAudio/AVAudioSettings.h>
#import <AVFAudio/AVAudioPlayer.h>
#import <AVFAudio/AVAudioRecorder.h>
