/* cerise: CFHTTPMessage. */
#ifndef _CERISE_CFHTTPMESSAGE_H_
#define _CERISE_CFHTTPMESSAGE_H_
#include <CFNetwork/CFNetworkDefs.h>
CF_ASSUME_NONNULL_BEGIN
CF_EXTERN_C_BEGIN
CFN_EXPORT const CFStringRef kCFHTTPVersion1_0;
CFN_EXPORT const CFStringRef kCFHTTPVersion1_1;
CFN_EXPORT const CFStringRef kCFHTTPVersion2_0 API_AVAILABLE(ios(8.0));
CFN_EXPORT const CFStringRef kCFHTTPVersion3_0 API_AVAILABLE(ios(13.0));
CFN_EXPORT const CFStringRef kCFHTTPAuthenticationSchemeBasic;
CFN_EXPORT const CFStringRef kCFHTTPAuthenticationSchemeDigest;
CFN_EXPORT const CFStringRef kCFHTTPAuthenticationSchemeNTLM;
CFN_EXPORT const CFStringRef kCFHTTPAuthenticationSchemeNegotiate;
typedef struct CF_BRIDGED_MUTABLE_TYPE(id) __CFHTTPMessage *CFHTTPMessageRef;
CFN_EXPORT CFTypeID CFHTTPMessageGetTypeID(void);
CFN_EXPORT CFHTTPMessageRef CFHTTPMessageCreateRequest(CFAllocatorRef _Nullable alloc, CFStringRef requestMethod, CFURLRef url, CFStringRef httpVersion);
CFN_EXPORT CFHTTPMessageRef CFHTTPMessageCreateResponse(CFAllocatorRef _Nullable alloc, CFIndex statusCode, CFStringRef _Nullable statusDescription, CFStringRef httpVersion);
CFN_EXPORT CFHTTPMessageRef CFHTTPMessageCreateEmpty(CFAllocatorRef _Nullable alloc, Boolean isRequest);
CFN_EXPORT CFHTTPMessageRef CFHTTPMessageCreateCopy(CFAllocatorRef _Nullable alloc, CFHTTPMessageRef message);
CFN_EXPORT Boolean CFHTTPMessageIsRequest(CFHTTPMessageRef message);
CFN_EXPORT CFStringRef CFHTTPMessageCopyVersion(CFHTTPMessageRef message);
CFN_EXPORT CFDataRef _Nullable CFHTTPMessageCopyBody(CFHTTPMessageRef message);
CFN_EXPORT void CFHTTPMessageSetBody(CFHTTPMessageRef message, CFDataRef bodyData);
CFN_EXPORT CFStringRef _Nullable CFHTTPMessageCopyHeaderFieldValue(CFHTTPMessageRef message, CFStringRef headerField);
CFN_EXPORT CFDictionaryRef _Nullable CFHTTPMessageCopyAllHeaderFields(CFHTTPMessageRef message);
CFN_EXPORT void CFHTTPMessageSetHeaderFieldValue(CFHTTPMessageRef message, CFStringRef headerField, CFStringRef _Nullable value);
CFN_EXPORT Boolean CFHTTPMessageAppendBytes(CFHTTPMessageRef message, const UInt8 *newBytes, CFIndex numBytes);
CFN_EXPORT Boolean CFHTTPMessageIsHeaderComplete(CFHTTPMessageRef message);
CFN_EXPORT CFDataRef _Nullable CFHTTPMessageCopySerializedMessage(CFHTTPMessageRef message);
CFN_EXPORT CFURLRef _Nullable CFHTTPMessageCopyRequestURL(CFHTTPMessageRef request);
CFN_EXPORT CFStringRef _Nullable CFHTTPMessageCopyRequestMethod(CFHTTPMessageRef request);
CFN_EXPORT CFIndex CFHTTPMessageGetResponseStatusCode(CFHTTPMessageRef response);
CFN_EXPORT CFStringRef _Nullable CFHTTPMessageCopyResponseStatusLine(CFHTTPMessageRef response);
CF_EXTERN_C_END
CF_ASSUME_NONNULL_END
#endif
