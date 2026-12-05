/* cerise: CommonCrypto's random number generator. Written from Apple's
   documentation of CCRandomGenerateBytes. */
#ifndef _CC_COMMON_RANDOM_H_
#define _CC_COMMON_RANDOM_H_
#include <stddef.h>
#include <stdint.h>
#include <CommonCrypto/CommonCryptor.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef CCCryptorStatus CCRNGStatus;
/* Fills `bytes` with `count` cryptographically secure random bytes.
   Returns kCCSuccess, or an error status. */
CCRNGStatus CCRandomGenerateBytes(void *bytes, size_t count)
    __attribute__((availability(ios, introduced=8.0)));
#ifdef __cplusplus
}
#endif
#endif
