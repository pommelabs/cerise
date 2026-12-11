// Metal: draw a triangle into a CAMetalLayer's drawable and run a compute
// kernel, the calls a Metal app makes from its default library.
#import <Metal/Metal.h>
#import <QuartzCore/CAMetalLayer.h>

void SmokeMetal(CAMetalLayer *layer) {
  id<MTLDevice> device = MTLCreateSystemDefaultDevice();
  layer.device = device;
  layer.pixelFormat = MTLPixelFormatBGRA8Unorm;
  id<MTLCommandQueue> queue = [device newCommandQueue];
  NSError *error = nil;
  id<MTLLibrary> library = [device newDefaultLibraryWithBundle:[NSBundle mainBundle] error:&error];
  MTLRenderPipelineDescriptor *pd = [[MTLRenderPipelineDescriptor alloc] init];
  pd.vertexFunction = [library newFunctionWithName:@"vertex_main"];
  pd.fragmentFunction = [library newFunctionWithName:@"fragment_main"];
  pd.colorAttachments[0].pixelFormat = layer.pixelFormat;
  pd.colorAttachments[0].blendingEnabled = YES;
  pd.colorAttachments[0].sourceRGBBlendFactor = MTLBlendFactorSourceAlpha;
  pd.colorAttachments[0].destinationRGBBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
  id<MTLRenderPipelineState> pipeline = [device newRenderPipelineStateWithDescriptor:pd error:&error];

  id<CAMetalDrawable> drawable = [layer nextDrawable];
  MTLRenderPassDescriptor *rp = [MTLRenderPassDescriptor renderPassDescriptor];
  rp.colorAttachments[0].texture = drawable.texture;
  rp.colorAttachments[0].loadAction = MTLLoadActionClear;
  rp.colorAttachments[0].clearColor = MTLClearColorMake(0, 0, 0, 1);
  rp.colorAttachments[0].storeAction = MTLStoreActionStore;
  id<MTLCommandBuffer> cb = [queue commandBuffer];
  id<MTLRenderCommandEncoder> re = [cb renderCommandEncoderWithDescriptor:rp];
  static const float vertices[] = {0, 1, -1, -1, 1, -1};
  [re setRenderPipelineState:pipeline];
  [re setVertexBytes:vertices length:sizeof vertices atIndex:0];
  [re drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:3];
  [re endEncoding];
  [cb presentDrawable:drawable];
  [cb commit];

  id<MTLComputePipelineState> state =
      [device newComputePipelineStateWithFunction:[library newFunctionWithName:@"kernel_main"] error:&error];
  id<MTLBuffer> buffer = [device newBufferWithLength:4 options:MTLResourceStorageModeShared];
  *(uint32_t *)buffer.contents = 0;
  id<MTLCommandBuffer> cb2 = [queue commandBuffer];
  id<MTLComputeCommandEncoder> ce = [cb2 computeCommandEncoder];
  [ce setComputePipelineState:state];
  [ce setBuffer:buffer offset:0 atIndex:0];
  [ce dispatchThreadgroups:MTLSizeMake(16, 1, 1) threadsPerThreadgroup:MTLSizeMake(64, 1, 1)];
  [ce endEncoding];
  [cb2 addCompletedHandler:^(id<MTLCommandBuffer> done) {
    NSLog(@"%u %lu", *(uint32_t *)buffer.contents, (unsigned long)done.status);
  }];
  [cb2 commit];
  [cb2 waitUntilCompleted];
}
