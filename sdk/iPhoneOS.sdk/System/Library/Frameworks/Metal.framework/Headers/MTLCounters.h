/* cerise: GPU counters. The common counter and counter set names. Written
   from Apple's MTLCommonCounter and MTLCommonCounterSet documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *MTLCommonCounter NS_TYPED_ENUM API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterTimestamp API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterTessellationInputPatches API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterVertexInvocations API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterPostTessellationVertexInvocations API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterClipperInvocations API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterClipperPrimitivesOut API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterFragmentInvocations API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterFragmentsPassed API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterComputeKernelInvocations API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterTotalCycles API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterVertexCycles API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterTessellationCycles API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterPostTessellationVertexCycles API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterFragmentCycles API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounter const MTLCommonCounterRenderTargetWriteCycles API_AVAILABLE(ios(14.0));
typedef NSString *MTLCommonCounterSet NS_TYPED_ENUM API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounterSet const MTLCommonCounterSetTimestamp API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounterSet const MTLCommonCounterSetStageUtilization API_AVAILABLE(ios(14.0));
MTL_EXTERN MTLCommonCounterSet const MTLCommonCounterSetStatistic API_AVAILABLE(ios(14.0));
MTL_EXTERN NSErrorDomain const MTLCounterErrorDomain API_AVAILABLE(ios(14.0));
NS_ASSUME_NONNULL_END
