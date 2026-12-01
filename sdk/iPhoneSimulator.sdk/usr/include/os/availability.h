/* cerise: availability macros for the os/ and dispatch/ headers. */
#ifndef _CERISE_OS_AVAILABILITY_H_
#define _CERISE_OS_AVAILABILITY_H_
#include <Availability.h>
#ifndef API_DEPRECATED_WITH_REPLACEMENT
#define API_DEPRECATED_WITH_REPLACEMENT(...)
#endif
#ifndef API_UNAVAILABLE_BEGIN
#define API_UNAVAILABLE_BEGIN(...)
#define API_UNAVAILABLE_END
#endif
#ifndef SPI_AVAILABLE
#define SPI_AVAILABLE(...)
#endif
#endif
