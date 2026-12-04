// cerise: what the Foundation overlay's bodies call that Swift can't
// declare: a stack-or-heap scratch buffer, and Foundation SPI that Data uses.
// After the Swift project's stdlib/public/SwiftShims/FoundationOverlayShims.h
// and NSDataShims.h (swift-5.2.5-RELEASE), Copyright (c) 2014 - 2017 Apple
// Inc. and the Swift project authors, Apache License v2.0 with Runtime
// Library Exception. The overlay imports this module @_implementationOnly,
// so its interface never names it.
#import <Foundation/Foundation.h>
#import <alloca.h>
#import <stdlib.h>
#import <string.h>
#import <malloc/malloc.h>
#import <pthread.h>
#import <objc/message.h>
#import <mach/mach.h>
#import <sys/mman.h>

typedef struct {
    void *_Nonnull memory;
    size_t capacity;
    _Bool onStack;
} _ConditionalAllocationBuffer;

static inline _Bool _resizeConditionalAllocationBuffer(_ConditionalAllocationBuffer *_Nonnull buffer, size_t amt) {
    size_t amount = malloc_good_size(amt);
    if (amount <= buffer->capacity) { return 1; }
    void *newMemory;
    if (buffer->onStack) {
        newMemory = malloc(amount);
        if (newMemory == NULL) { return 0; }
        memcpy(newMemory, buffer->memory, buffer->capacity);
        buffer->onStack = 0;
    } else {
        newMemory = realloc(buffer->memory, amount);
        if (newMemory == NULL) { return 0; }
    }
    buffer->memory = newMemory;
    buffer->capacity = amount;
    return 1;
}

static inline _Bool _withStackOrHeapBuffer(size_t amount, void (__attribute__((noescape)) ^ _Nonnull applier)(_ConditionalAllocationBuffer *_Nonnull)) {
    _ConditionalAllocationBuffer buffer;
    buffer.capacity = malloc_good_size(amount);
    buffer.onStack = (pthread_main_np() != 0 ? buffer.capacity < 2048 : buffer.capacity < 512);
    buffer.memory = buffer.onStack ? alloca(buffer.capacity) : malloc(buffer.capacity);
    if (buffer.memory == NULL) { return 0; }
    applier(&buffer);
    if (!buffer.onStack) {
        free(buffer.memory);
    }
    return 1;
}

NS_ASSUME_NONNULL_BEGIN

// Data.Deallocator's .virtualMemory, .unmap and .free.
NS_INLINE void _cerise_NSDataDeallocateVM(void *mem, NSInteger length) {
    vm_deallocate(mach_task_self(), (vm_address_t)mem, (vm_size_t)length);
}

NS_INLINE void _cerise_NSDataDeallocateUnmap(void *mem, NSInteger length) {
    munmap(mem, (size_t)length);
}

NS_INLINE void _cerise_NSDataDeallocateFree(void *mem, NSInteger length) {
    (void)length;
    free(mem);
}

@interface NSData (FoundationSPI)
- (BOOL)_isCompact;
@end

// NSObject * keeps the importer from bridging the NSData to Data.
NS_INLINE BOOL __NSDataWriteToURL(NSObject *data, NSURL *url, NSDataWritingOptions writingOptions, NSError *_Nullable *_Nullable errorPtr) {
    return [(NSData *)data writeToURL:url options:writingOptions error:errorPtr];
}

NS_INLINE void __NSErrorPerformRecoverySelector(_Nullable id delegate, SEL selector, BOOL success, void *_Nullable contextInfo) {
    void (*msg)(_Nullable id, SEL, BOOL, void *_Nullable) =
        (void (*)(_Nullable id, SEL, BOOL, void *_Nullable))objc_msgSend;
    msg(delegate, selector, success, contextInfo);
}

NS_INLINE NSObject *__NSLocaleAutoupdating(void) {
    return [NSLocale autoupdatingCurrentLocale];
}

NS_INLINE NSObject *__NSLocaleCurrent(void) {
    return [NSLocale currentLocale];
}

NS_INLINE BOOL __NSLocaleIsAutoupdating(NSObject *locale) {
    return locale == (NSObject *)[NSLocale autoupdatingCurrentLocale];
}

NS_INLINE NSObject *__NSTimeZoneAutoupdating(void) {
    return [NSTimeZone localTimeZone];
}

NS_INLINE NSObject *__NSTimeZoneCurrent(void) {
    return [NSTimeZone systemTimeZone];
}

NS_INLINE BOOL __NSTimeZoneIsAutoupdating(NSObject *timeZone) {
    return timeZone == (NSObject *)[NSTimeZone localTimeZone];
}

NS_INLINE NSObject *__NSCalendarAutoupdating(void) {
    return [NSCalendar autoupdatingCurrentCalendar];
}

NS_INLINE NSObject *__NSCalendarCurrent(void) {
    return [NSCalendar currentCalendar];
}

NS_INLINE NSObject * _Nullable __NSCalendarCreate(NSCalendarIdentifier identifier) {
    return [[NSCalendar alloc] initWithCalendarIdentifier:identifier];
}

NS_INLINE BOOL __NSCalendarIsAutoupdating(NSObject *calendar) {
    return calendar == (NSObject *)[NSCalendar autoupdatingCurrentCalendar];
}

NS_ASSUME_NONNULL_END

// From NSDictionaryShims.h: fills C arrays with a dictionary's values and keys.
// The dictionary is an id so that Swift passes it unbridged.
static inline void __NSDictionaryGetObjects(id _Nonnull nsDictionary, void *_Nullable objects, void *_Nullable keys, NSInteger count) {
    [(NSDictionary *)nsDictionary getObjects:(__unsafe_unretained id _Nonnull *)objects andKeys:(__unsafe_unretained id _Nonnull *)keys count:(NSUInteger)count];
}

// From NSIndexSetShims.h: NSIndexSet's ranges, which IndexSet walks.
@interface NSIndexSet (NSRanges)
- (NSUInteger)rangeCount;
- (NSRange)rangeAtIndex:(NSUInteger)rangeIndex;
- (NSUInteger)_indexOfRangeContainingIndex:(NSUInteger)value;
@end

static inline NSUInteger __NSIndexSetRangeCount(id _Nonnull self_) {
    return [(NSIndexSet *)self_ rangeCount];
}

static inline void __NSIndexSetRangeAtIndex(id _Nonnull self_, NSInteger rangeIndex, NSUInteger *_Nonnull location, NSUInteger *_Nonnull length) {
    NSRange result = [(NSIndexSet *)self_ rangeAtIndex:(NSUInteger)rangeIndex];
    *location = result.location;
    *length = result.length;
}

static inline NSUInteger __NSIndexSetIndexOfRangeContainingIndex(id _Nonnull self_, NSInteger index) {
    return [(NSIndexSet *)self_ _indexOfRangeContainingIndex:(NSUInteger)index];
}

// From FoundationOverlayShims.h: KVO's note that the Swift overlay is in use.
@protocol _NSKVOCompatibilityShim <NSObject>
+ (void)_noteProcessHasUsedKVOSwiftOverlay;
@end

// IndexPath keeps two-index paths inline; it makes their NSIndexPath here
// (the 5.2.5 overlay called a private Foundation function for this).
static inline NSIndexPath *_Nonnull __NSIndexPathCreateFromPair(NSInteger first, NSInteger second) {
    NSUInteger indexes[2] = {(NSUInteger)first, (NSUInteger)second};
    return [[NSIndexPath alloc] initWithIndexes:indexes length:2];
}

// NSCoder's decodeObject(of: [AnyClass]?, forKey:) passes its classes as an
// NSSet; Swift can't spell NSSet<Class> as a Set, so the call goes through
// here.
static inline id _Nullable __NSCoderDecodeObjectOfClassesForKey(NSCoder *_Nonnull coder, id _Nullable classes, NSString *_Nonnull key) {
    return [coder decodeObjectOfClasses:(NSSet *)classes forKey:key];
}
