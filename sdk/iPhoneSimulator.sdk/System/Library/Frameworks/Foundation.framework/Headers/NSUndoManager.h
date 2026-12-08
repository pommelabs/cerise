/* cerise: NSUndoManager. */
#import <Foundation/NSObject.h>
#import <Foundation/NSString.h>
#import <Foundation/NSNotification.h>
#import <Foundation/NSRunLoop.h>
NS_ASSUME_NONNULL_BEGIN
@class NSArray<ObjectType>;
@interface NSUndoManager : NSObject
- (void)beginUndoGrouping;
- (void)endUndoGrouping;
@property (readonly) NSInteger groupingLevel;
- (void)disableUndoRegistration;
- (void)enableUndoRegistration;
@property (readonly, getter=isUndoRegistrationEnabled) BOOL undoRegistrationEnabled;
@property BOOL groupsByEvent;
@property NSUInteger levelsOfUndo;
@property (copy) NSArray<NSRunLoopMode> *runLoopModes;
- (void)undo;
- (void)redo;
- (void)undoNestedGroup;
@property (readonly) BOOL canUndo;
@property (readonly) BOOL canRedo;
@property (readonly, getter=isUndoing) BOOL undoing;
@property (readonly, getter=isRedoing) BOOL redoing;
- (void)removeAllActions;
- (void)removeAllActionsWithTarget:(id)target;
- (void)registerUndoWithTarget:(id)target selector:(SEL)selector object:(nullable id)anObject;
- (id)prepareWithInvocationTarget:(id)target;
- (void)registerUndoWithTarget:(id)target handler:(void (^)(id target))undoHandler;
- (void)setActionName:(NSString *)actionName;
@property (readonly, copy) NSString *undoActionName;
@property (readonly, copy) NSString *redoActionName;
@end
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerCheckpointNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerWillUndoChangeNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerWillRedoChangeNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerDidUndoChangeNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerDidRedoChangeNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerDidOpenUndoGroupNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerWillCloseUndoGroupNotification;
FOUNDATION_EXPORT NSNotificationName const NSUndoManagerDidCloseUndoGroupNotification API_AVAILABLE(ios(5.0));
NS_ASSUME_NONNULL_END
