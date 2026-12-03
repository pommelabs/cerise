/* cerise: Metal's error domains and user-info keys. Written from Apple's
   Metal documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
MTL_EXTERN NSErrorDomain const MTLBinaryArchiveDomain API_AVAILABLE(ios(14.0));
MTL_EXTERN NSErrorDomain const MTLIOErrorDomain API_AVAILABLE(ios(16.0));
MTL_EXTERN NSErrorDomain const MTLLogStateErrorDomain API_AVAILABLE(ios(18.0));
MTL_EXTERN NSErrorDomain const MTLTensorDomain API_AVAILABLE(ios(26.0));
MTL_EXTERN NSErrorUserInfoKey const MTLCommandBufferEncoderInfoErrorKey API_AVAILABLE(ios(14.0));
NS_ASSUME_NONNULL_END
