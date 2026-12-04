/* cerise: libcompression's C interface: buffer and stream compression with
   LZ4, zlib (raw deflate), LZMA, LZFSE, LZBITMAP and Brotli.
   Written from developer.apple.com/documentation/compression. */
#ifndef __CERISE_COMPRESSION_H__
#define __CERISE_COMPRESSION_H__
#include <stddef.h>
#include <stdint.h>
#include <Availability.h>
#include <sys/cdefs.h>

__BEGIN_DECLS
#if __has_feature(assume_nonnull)
_Pragma("clang assume_nonnull begin")
#endif

typedef enum {
    COMPRESSION_LZ4 = 0x100,
    COMPRESSION_LZ4_RAW = 0x101,
    COMPRESSION_ZLIB = 0x205,
    COMPRESSION_LZMA = 0x306,
    COMPRESSION_LZFSE = 0x801,
    COMPRESSION_LZBITMAP = 0x702,
    COMPRESSION_BROTLI = 0xB02,
} compression_algorithm;

extern size_t compression_encode_scratch_buffer_size(compression_algorithm algorithm);
extern size_t compression_encode_buffer(uint8_t * __restrict dst_buffer, size_t dst_size,
    const uint8_t * __restrict src_buffer, size_t src_size,
    void * __restrict _Nullable scratch_buffer, compression_algorithm algorithm);
extern size_t compression_decode_scratch_buffer_size(compression_algorithm algorithm);
extern size_t compression_decode_buffer(uint8_t * __restrict dst_buffer, size_t dst_size,
    const uint8_t * __restrict src_buffer, size_t src_size,
    void * __restrict _Nullable scratch_buffer, compression_algorithm algorithm);

typedef struct {
    uint8_t *dst_ptr;
    size_t dst_size;
    const uint8_t *src_ptr;
    size_t src_size;
    void * _Nullable state;
} compression_stream;

typedef enum {
    COMPRESSION_STREAM_ENCODE = 0,
    COMPRESSION_STREAM_DECODE = 1,
} compression_stream_operation;

enum {
    COMPRESSION_STREAM_FINALIZE = 0x0001,
};
typedef int compression_stream_flags;

typedef enum {
    COMPRESSION_STATUS_OK = 0,
    COMPRESSION_STATUS_ERROR = -1,
    COMPRESSION_STATUS_END = 1,
} compression_status;

extern compression_status compression_stream_init(compression_stream *stream,
    compression_stream_operation operation, compression_algorithm algorithm);
extern compression_status compression_stream_process(compression_stream *stream, int flags);
extern compression_status compression_stream_destroy(compression_stream *stream);

#if __has_feature(assume_nonnull)
_Pragma("clang assume_nonnull end")
#endif
__END_DECLS
#endif
