/* cerise: NSXPCConnection, NSXPCListener and NSXPCInterface. On iOS a
   connection reaches an app extension's service through an endpoint (as
   ExtensionKit hands one over); there are no named Mach services. */
#import <Foundation/NSObject.h>
#import <Foundation/NSCoder.h>
#include <sys/types.h>
@class NSString, NSSet<ObjectType>, NSError, NSXPCInterface, NSXPCListenerEndpoint, NSXPCListener, Protocol;
NS_ASSUME_NONNULL_BEGIN

@protocol NSXPCProxyCreating
- (id)remoteObjectProxy;
- (id)remoteObjectProxyWithErrorHandler:(void (^)(NSError *error))handler;
@optional
- (id)synchronousRemoteObjectProxyWithErrorHandler:(void (^)(NSError *error))handler API_AVAILABLE(ios(11.0));
@end

typedef NS_OPTIONS(NSUInteger, NSXPCConnectionOptions) {
    NSXPCConnectionPrivileged = (1 << 12UL),
} API_AVAILABLE(ios(6.0));

API_AVAILABLE(ios(6.0))
@interface NSXPCConnection : NSObject <NSXPCProxyCreating>
- (instancetype)initWithServiceName:(NSString *)serviceName API_UNAVAILABLE(ios);
- (instancetype)initWithMachServiceName:(NSString *)name options:(NSXPCConnectionOptions)options API_UNAVAILABLE(ios);
- (instancetype)initWithListenerEndpoint:(NSXPCListenerEndpoint *)endpoint;
@property (nullable, readonly, copy) NSString *serviceName;
@property (readonly, retain) NSXPCListenerEndpoint *endpoint;
@property (nullable, retain) NSXPCInterface *exportedInterface;
@property (nullable, retain) id exportedObject;
@property (nullable, retain) NSXPCInterface *remoteObjectInterface;
@property (readonly, retain) id remoteObjectProxy;
- (id)remoteObjectProxyWithErrorHandler:(void (^)(NSError *error))handler;
- (id)synchronousRemoteObjectProxyWithErrorHandler:(void (^)(NSError *error))handler API_AVAILABLE(ios(11.0));
@property (nullable, copy) void (^interruptionHandler)(void);
@property (nullable, copy) void (^invalidationHandler)(void);
- (void)resume;
- (void)suspend;
- (void)activate API_AVAILABLE(ios(14.0));
- (void)invalidate;
@property (readonly) pid_t processIdentifier;
@property (readonly) uid_t effectiveUserIdentifier;
@property (readonly) gid_t effectiveGroupIdentifier;
+ (nullable NSXPCConnection *)currentConnection API_AVAILABLE(ios(8.0));
- (void)scheduleSendBarrierBlock:(void (^)(void))block API_AVAILABLE(ios(13.0));
- (void)setCodeSigningRequirement:(NSString *)requirement API_AVAILABLE(ios(17.0));
@end

@protocol NSXPCListenerDelegate <NSObject>
@optional
- (BOOL)listener:(NSXPCListener *)listener shouldAcceptNewConnection:(NSXPCConnection *)newConnection;
@end

API_AVAILABLE(ios(6.0))
@interface NSXPCListener : NSObject
+ (NSXPCListener *)serviceListener;
+ (NSXPCListener *)anonymousListener;
- (instancetype)initWithMachServiceName:(NSString *)name NS_DESIGNATED_INITIALIZER API_UNAVAILABLE(ios);
@property (nullable, weak) id <NSXPCListenerDelegate> delegate;
@property (readonly, retain) NSXPCListenerEndpoint *endpoint;
- (void)resume;
- (void)suspend;
- (void)activate API_AVAILABLE(ios(14.0));
- (void)invalidate;
- (void)setConnectionCodeSigningRequirement:(NSString *)requirement API_AVAILABLE(ios(17.0));
@end

API_AVAILABLE(ios(6.0))
@interface NSXPCInterface : NSObject
+ (NSXPCInterface *)interfaceWithProtocol:(Protocol *)protocol;
@property (assign) Protocol *protocol;
- (void)setClasses:(NSSet<Class> *)classes forSelector:(SEL)sel argumentIndex:(NSUInteger)arg ofReply:(BOOL)ofReply;
- (NSSet<Class> *)classesForSelector:(SEL)sel argumentIndex:(NSUInteger)arg ofReply:(BOOL)ofReply;
- (void)setInterface:(NSXPCInterface *)ifc forSelector:(SEL)sel argumentIndex:(NSUInteger)arg ofReply:(BOOL)ofReply;
- (nullable NSXPCInterface *)interfaceForSelector:(SEL)sel argumentIndex:(NSUInteger)arg ofReply:(BOOL)ofReply;
@end

API_AVAILABLE(ios(6.0))
@interface NSXPCListenerEndpoint : NSObject <NSSecureCoding>
@end

API_AVAILABLE(ios(6.0))
@interface NSXPCCoder : NSCoder
@property (nullable, readonly, strong) NSXPCConnection *connection API_AVAILABLE(ios(7.0));
@end

NS_ASSUME_NONNULL_END
