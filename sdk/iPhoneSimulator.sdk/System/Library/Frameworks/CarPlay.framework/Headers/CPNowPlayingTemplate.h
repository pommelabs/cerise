/* cerise: CPNowPlayingTemplate, the shared Now Playing screen, and its
   buttons. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <CarPlay/CPTemplate.h>
NS_ASSUME_NONNULL_BEGIN
@class CPNowPlayingTemplate;
API_AVAILABLE(ios(14.0))
@interface CPNowPlayingButton : NSObject <NSSecureCoding>
- (instancetype)initWithHandler:(void (^_Nullable)(__kindof CPNowPlayingButton *))handler NS_DESIGNATED_INITIALIZER;
@property (nonatomic, assign, getter=isEnabled) BOOL enabled;
@property (nonatomic, assign, getter=isSelected) BOOL selected;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(14.0)) @interface CPNowPlayingShuffleButton : CPNowPlayingButton @end
API_AVAILABLE(ios(14.0)) @interface CPNowPlayingAddToLibraryButton : CPNowPlayingButton @end
API_AVAILABLE(ios(14.0)) @interface CPNowPlayingMoreButton : CPNowPlayingButton @end
API_AVAILABLE(ios(14.0)) @interface CPNowPlayingPlaybackRateButton : CPNowPlayingButton @end
API_AVAILABLE(ios(14.0)) @interface CPNowPlayingRepeatButton : CPNowPlayingButton @end
API_AVAILABLE(ios(14.0))
@interface CPNowPlayingImageButton : CPNowPlayingButton
- (instancetype)initWithImage:(UIImage *)image handler:(void (^_Nullable)(__kindof CPNowPlayingButton *))handler;
@property (nonatomic, strong, readonly, nullable) UIImage *image;
@end
API_AVAILABLE(ios(14.0))
@protocol CPNowPlayingTemplateObserver <NSObject>
@optional
- (void)nowPlayingTemplateUpNextButtonTapped:(CPNowPlayingTemplate *)nowPlayingTemplate;
- (void)nowPlayingTemplateAlbumArtistButtonTapped:(CPNowPlayingTemplate *)nowPlayingTemplate;
@end
API_AVAILABLE(ios(14.0))
@interface CPNowPlayingTemplate : CPTemplate
@property (class, nonatomic, readonly, strong) CPNowPlayingTemplate *sharedTemplate;
@property (nonatomic, readonly, strong) NSArray<CPNowPlayingButton *> *nowPlayingButtons;
@property (nonatomic, assign, getter=isUpNextButtonEnabled) BOOL upNextButtonEnabled;
@property (nonatomic, copy) NSString *upNextTitle;
@property (nonatomic, assign, getter=isAlbumArtistButtonEnabled) BOOL albumArtistButtonEnabled;
- (void)updateNowPlayingButtons:(NSArray<CPNowPlayingButton *> *)nowPlayingButtons;
- (void)addObserver:(id<CPNowPlayingTemplateObserver>)observer;
- (void)removeObserver:(id<CPNowPlayingTemplateObserver>)observer;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
