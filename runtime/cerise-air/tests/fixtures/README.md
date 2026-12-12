# Test shaders

`flutter-entity.metallib` and `flutter-lib1.metallib` are two of the Metal
libraries embedded in `Flutter.framework` from a Flutter 3.x iOS release
build: Impeller's entity shaders and its other shaders. Flutter is
Copyright 2014 The Flutter Authors, under the BSD 3-Clause licence
(<https://github.com/flutter/flutter/blob/master/LICENSE>).

`compute/` holds compute kernels written for cerise (`compute.metal`, MIT),
`compute.metallib`, what Apple's Metal compiler (Xcode 27.2) makes of them
for iOS, and `reference/`, what an Apple M6 GPU computed with them. Its
`make.sh` rebuilds both on a Mac.

`cocoaspice.metallib` is CocoaSpice's display shaders (`CSShaders.metal`,
from <https://github.com/utmapp/CocoaSpice>, Apache 2.0), as banane's Metal
compiler builds them for UTM. Its stage-in members have no `[[user(...)]]`
attributes, so its varyings are named `generated(...)`.
