/* cerise: Metal umbrella. A subset: the system default device and the
 * descriptor classes, constants and error domains that engines such as
 * Godot and MoltenVK reference when they link. Devices, command queues and
 * encoders are protocols, so their methods need no link symbols.
 *
 * Written from Apple's public Metal documentation
 * (developer.apple.com/documentation/metal).
 */
#import <Metal/MTLDefines.h>
#import <Metal/MTLPixelFormat.h>
#import <Metal/MTLDevice.h>
#import <Metal/MTLDescriptors.h>
#import <Metal/MTLCounters.h>
#import <Metal/MTLErrors.h>
#import <Metal/MTLCaptureManager.h>
