/* cerise: Metal umbrella. The device and the objects it creates: buffers,
 * textures, samplers, libraries, pipelines, command queues, buffers and
 * encoders, events, and the descriptor classes that configure them.
 *
 * Written from Apple's public Metal documentation
 * (developer.apple.com/documentation/metal).
 */
#import <Metal/MTLDefines.h>
#import <Metal/MTLTypes.h>
#import <Metal/MTLPixelFormat.h>
#import <Metal/MTLResource.h>
#import <Metal/MTLBuffer.h>
#import <Metal/MTLTexture.h>
#import <Metal/MTLSampler.h>
#import <Metal/MTLDepthStencil.h>
#import <Metal/MTLLibrary.h>
#import <Metal/MTLRenderPipeline.h>
#import <Metal/MTLRenderPass.h>
#import <Metal/MTLVertexDescriptor.h>
#import <Metal/MTLDrawable.h>
#import <Metal/MTLEvent.h>
#import <Metal/MTLCommandEncoder.h>
#import <Metal/MTLRenderCommandEncoder.h>
#import <Metal/MTLBlitCommandEncoder.h>
#import <Metal/MTLComputeCommandEncoder.h>
#import <Metal/MTLCommandQueue.h>
#import <Metal/MTLDevice.h>
#import <Metal/MTLDescriptors.h>
#import <Metal/MTLCounters.h>
#import <Metal/MTLErrors.h>
#import <Metal/MTLCaptureManager.h>
