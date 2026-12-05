/* cerise: availability. Version numbers follow the documented scheme
   (major * 10000 + minor * 100; macOS 10.x uses 10x0 before 10.10). The
   annotation macros expand to clang availability attributes where they
   affect Swift import, and to nothing otherwise. */
#ifndef __CERISE_AVAILABILITY__
#define __CERISE_AVAILABILITY__

#define __IPHONE_2_0 20000
#define __IPHONE_2_1 20100
#define __IPHONE_2_2 20200
#define __IPHONE_3_0 30000
#define __IPHONE_3_1 30100
#define __IPHONE_3_2 30200
#define __IPHONE_4_0 40000
#define __IPHONE_4_1 40100
#define __IPHONE_4_2 40200
#define __IPHONE_4_3 40300
#define __IPHONE_5_0 50000
#define __IPHONE_5_1 50100
#define __IPHONE_6_0 60000
#define __IPHONE_6_1 60100
#define __IPHONE_7_0 70000
#define __IPHONE_7_1 70100
#define __IPHONE_8_0 80000
#define __IPHONE_8_1 80100
#define __IPHONE_8_2 80200
#define __IPHONE_8_3 80300
#define __IPHONE_8_4 80400
#define __IPHONE_9_0 90000
#define __IPHONE_9_1 90100
#define __IPHONE_9_2 90200
#define __IPHONE_9_3 90300
#define __IPHONE_10_0 100000
#define __IPHONE_10_1 100100
#define __IPHONE_10_2 100200
#define __IPHONE_10_3 100300
#define __IPHONE_11_0 110000
#define __IPHONE_11_1 110100
#define __IPHONE_11_2 110200
#define __IPHONE_11_3 110300
#define __IPHONE_11_4 110400
#define __IPHONE_12_0 120000
#define __IPHONE_12_1 120100
#define __IPHONE_12_2 120200
#define __IPHONE_12_3 120300
#define __IPHONE_12_4 120400
#define __IPHONE_13_0 130000
#define __IPHONE_13_1 130100
#define __IPHONE_13_2 130200
#define __IPHONE_13_3 130300
#define __IPHONE_13_4 130400
#define __IPHONE_13_5 130500
#define __IPHONE_13_6 130600
#define __IPHONE_13_7 130700
#define __IPHONE_14_0 140000
#define __IPHONE_14_1 140100
#define __IPHONE_14_2 140200
#define __IPHONE_14_3 140300
#define __IPHONE_14_4 140400
#define __IPHONE_14_5 140500
#define __IPHONE_14_6 140600
#define __IPHONE_15_0 150000
#define __IPHONE_15_1 150100
#define __IPHONE_15_2 150200
#define __IPHONE_15_3 150300
#define __IPHONE_15_4 150400
#define __IPHONE_15_5 150500
#define __IPHONE_15_6 150600
#define __IPHONE_16_0 160000
#define __IPHONE_16_1 160100
#define __IPHONE_16_2 160200
#define __IPHONE_16_3 160300
#define __IPHONE_16_4 160400
#define __IPHONE_16_5 160500
#define __IPHONE_16_6 160600
#define __IPHONE_17_0 170000
#define __IPHONE_17_1 170100
#define __IPHONE_17_2 170200
#define __IPHONE_17_3 170300
#define __IPHONE_17_4 170400
#define __IPHONE_17_5 170500
#define __IPHONE_17_6 170600
#define __IPHONE_18_0 180000
#define __IPHONE_18_1 180100
#define __IPHONE_18_2 180200
#define __IPHONE_18_3 180300
#define __IPHONE_18_4 180400
#define __IPHONE_18_5 180500
#define __IPHONE_18_6 180600
#define __IPHONE_26_0 260000
#define __IPHONE_26_1 260100
#define __IPHONE_26_2 260200
#define __IPHONE_26_3 260300
#define __IPHONE_26_4 260400
#define __IPHONE_27_0 270000
#define __IPHONE_27_1 270100
#define __IPHONE_27_2 270200
#define __TVOS_9_0 90000
#define __TVOS_9_1 90100
#define __TVOS_9_2 90200
#define __TVOS_9_3 90300
#define __TVOS_10_0 100000
#define __TVOS_10_1 100100
#define __TVOS_10_2 100200
#define __TVOS_10_3 100300
#define __TVOS_11_0 110000
#define __TVOS_11_1 110100
#define __TVOS_11_2 110200
#define __TVOS_11_3 110300
#define __TVOS_11_4 110400
#define __TVOS_12_0 120000
#define __TVOS_12_1 120100
#define __TVOS_12_2 120200
#define __TVOS_12_3 120300
#define __TVOS_12_4 120400
#define __TVOS_13_0 130000
#define __TVOS_13_1 130100
#define __TVOS_13_2 130200
#define __TVOS_13_3 130300
#define __TVOS_13_4 130400
#define __TVOS_13_5 130500
#define __TVOS_13_6 130600
#define __TVOS_13_7 130700
#define __TVOS_14_0 140000
#define __TVOS_14_1 140100
#define __TVOS_14_2 140200
#define __TVOS_14_3 140300
#define __TVOS_14_4 140400
#define __TVOS_14_5 140500
#define __TVOS_14_6 140600
#define __TVOS_15_0 150000
#define __TVOS_15_1 150100
#define __TVOS_15_2 150200
#define __TVOS_15_3 150300
#define __TVOS_15_4 150400
#define __TVOS_15_5 150500
#define __TVOS_15_6 150600
#define __TVOS_16_0 160000
#define __TVOS_16_1 160100
#define __TVOS_16_2 160200
#define __TVOS_16_3 160300
#define __TVOS_16_4 160400
#define __TVOS_16_5 160500
#define __TVOS_16_6 160600
#define __TVOS_17_0 170000
#define __TVOS_17_1 170100
#define __TVOS_17_2 170200
#define __TVOS_17_3 170300
#define __TVOS_17_4 170400
#define __TVOS_17_5 170500
#define __TVOS_17_6 170600
#define __TVOS_18_0 180000
#define __TVOS_18_1 180100
#define __TVOS_18_2 180200
#define __TVOS_18_3 180300
#define __TVOS_18_4 180400
#define __TVOS_18_5 180500
#define __TVOS_18_6 180600
#define __TVOS_26_0 260000
#define __TVOS_26_1 260100
#define __TVOS_26_2 260200
#define __TVOS_26_3 260300
#define __TVOS_26_4 260400
#define __TVOS_27_0 270000
#define __TVOS_27_1 270100
#define __TVOS_27_2 270200
#define __WATCHOS_2_0 20000
#define __WATCHOS_2_1 20100
#define __WATCHOS_2_2 20200
#define __WATCHOS_2_3 20300
#define __WATCHOS_2_4 20400
#define __WATCHOS_3_0 30000
#define __WATCHOS_3_1 30100
#define __WATCHOS_3_2 30200
#define __WATCHOS_3_3 30300
#define __WATCHOS_3_4 30400
#define __WATCHOS_4_0 40000
#define __WATCHOS_4_1 40100
#define __WATCHOS_4_2 40200
#define __WATCHOS_4_3 40300
#define __WATCHOS_4_4 40400
#define __WATCHOS_5_0 50000
#define __WATCHOS_5_1 50100
#define __WATCHOS_5_2 50200
#define __WATCHOS_5_3 50300
#define __WATCHOS_5_4 50400
#define __WATCHOS_6_0 60000
#define __WATCHOS_6_1 60100
#define __WATCHOS_6_2 60200
#define __WATCHOS_6_3 60300
#define __WATCHOS_6_4 60400
#define __WATCHOS_7_0 70000
#define __WATCHOS_7_1 70100
#define __WATCHOS_7_2 70200
#define __WATCHOS_7_3 70300
#define __WATCHOS_7_4 70400
#define __WATCHOS_8_0 80000
#define __WATCHOS_8_1 80100
#define __WATCHOS_8_2 80200
#define __WATCHOS_8_3 80300
#define __WATCHOS_8_4 80400
#define __WATCHOS_9_0 90000
#define __WATCHOS_9_1 90100
#define __WATCHOS_9_2 90200
#define __WATCHOS_9_3 90300
#define __WATCHOS_9_4 90400
#define __WATCHOS_10_0 100000
#define __WATCHOS_10_1 100100
#define __WATCHOS_10_2 100200
#define __WATCHOS_10_3 100300
#define __WATCHOS_10_4 100400
#define __WATCHOS_11_0 110000
#define __WATCHOS_11_1 110100
#define __WATCHOS_11_2 110200
#define __WATCHOS_11_3 110300
#define __WATCHOS_11_4 110400
#define __WATCHOS_26_0 260000
#define __WATCHOS_26_1 260100
#define __WATCHOS_26_2 260200
#define __WATCHOS_26_3 260300
#define __WATCHOS_26_4 260400
#define __WATCHOS_27_0 270000
#define __WATCHOS_27_1 270100
#define __WATCHOS_27_2 270200
#define __WATCHOS_27_3 270300
#define __WATCHOS_27_4 270400
#define __MAC_10_0 1000
#define __MAC_10_1 1010
#define __MAC_10_2 1020
#define __MAC_10_3 1030
#define __MAC_10_4 1040
#define __MAC_10_5 1050
#define __MAC_10_6 1060
#define __MAC_10_7 1070
#define __MAC_10_8 1080
#define __MAC_10_9 1090
#define __MAC_10_10 101000
#define __MAC_10_11 101100
#define __MAC_10_12 101200
#define __MAC_10_13 101300
#define __MAC_10_14 101400
#define __MAC_10_15 101500
#define __MAC_11_0 110000
#define __MAC_11_1 110100
#define __MAC_11_2 110200
#define __MAC_11_3 110300
#define __MAC_11_4 110400
#define __MAC_11_5 110500
#define __MAC_11_6 110600
#define __MAC_12_0 120000
#define __MAC_12_1 120100
#define __MAC_12_2 120200
#define __MAC_12_3 120300
#define __MAC_12_4 120400
#define __MAC_12_5 120500
#define __MAC_12_6 120600
#define __MAC_13_0 130000
#define __MAC_13_1 130100
#define __MAC_13_2 130200
#define __MAC_13_3 130300
#define __MAC_13_4 130400
#define __MAC_13_5 130500
#define __MAC_13_6 130600
#define __MAC_14_0 140000
#define __MAC_14_1 140100
#define __MAC_14_2 140200
#define __MAC_14_3 140300
#define __MAC_14_4 140400
#define __MAC_14_5 140500
#define __MAC_14_6 140600
#define __MAC_15_0 150000
#define __MAC_15_1 150100
#define __MAC_15_2 150200
#define __MAC_15_3 150300
#define __MAC_15_4 150400
#define __MAC_15_5 150500
#define __MAC_15_6 150600
#define __MAC_26_0 260000
#define __MAC_26_1 260100
#define __MAC_26_2 260200
#define __MAC_26_3 260300
#define __MAC_26_4 260400
#define __MAC_26_5 260500
#define __MAC_26_6 260600
#define __MAC_27_0 270000
#define __MAC_27_1 270100
#define __MAC_27_2 270200
#define __MAC_27_3 270300
#define __MAC_27_4 270400
#define __MAC_27_5 270500
#define __MAC_27_6 270600
#define __MAC_NA 9999
#define __IPHONE_NA 99999
#define __TVOS_NA 99999
#define __WATCHOS_NA 99999

#define __IPHONE_OS_VERSION_MAX_ALLOWED __IPHONE_27_2
#ifndef __IPHONE_OS_VERSION_MIN_REQUIRED
#ifdef __ENVIRONMENT_IPHONE_OS_VERSION_MIN_REQUIRED__
#define __IPHONE_OS_VERSION_MIN_REQUIRED __ENVIRONMENT_IPHONE_OS_VERSION_MIN_REQUIRED__
#endif
#endif

#define __API_TO_BE_DEPRECATED 100000
#define __API_TO_BE_DEPRECATED_IOS 100000
#define __API_TO_BE_DEPRECATED_MACOS 100000

#define __OSX_AVAILABLE_STARTING(m, i)
#define __OSX_AVAILABLE_BUT_DEPRECATED(...)
#define __OSX_AVAILABLE_BUT_DEPRECATED_MSG(...)
#define __OSX_AVAILABLE(v)
#define __IOS_AVAILABLE(v)
#define __TVOS_AVAILABLE(v)
#define __WATCHOS_AVAILABLE(v)
#define __OSX_UNAVAILABLE
#define __IOS_UNAVAILABLE __attribute__((availability(ios, unavailable)))
#define __TVOS_UNAVAILABLE
#define __WATCHOS_UNAVAILABLE
#define __IOS_PROHIBITED __attribute__((availability(ios, unavailable)))
#define __TVOS_PROHIBITED
#define __WATCHOS_PROHIBITED
#define __OSX_DEPRECATED(...)
#define __IOS_DEPRECATED(...)
#define __API_AVAILABLE(...)
#define __API_UNAVAILABLE(...)
#define __API_DEPRECATED(...)
#define __API_DEPRECATED_WITH_REPLACEMENT(...)
#define __SPI_AVAILABLE(...)

/* API_AVAILABLE records when an API arrived on iOS, as Apple's SDK does, so
   that Swift sees the same availability: an override or a conformance
   marked @available(iOS N, *) must match what it overrides. Only the iOS
   version is kept; the other platforms expand to nothing. */
#define __CERISE_AV_ios(v) __attribute__((availability(ios, introduced = v)))
#define __CERISE_AV_macos(...)
#define __CERISE_AV_macosx(...)
#define __CERISE_AV_macCatalyst(...)
#define __CERISE_AV_tvos(...)
#define __CERISE_AV_watchos(...)
#define __CERISE_AV_visionos(...)
#define __CERISE_AV_xros(...)
#define __CERISE_AV_driverkit(...)
#define __CERISE_AV_bridgeos(...)
#define __CERISE_AV1(a) __CERISE_AV_##a
#define __CERISE_AV2(a, ...) __CERISE_AV_##a __CERISE_AV1(__VA_ARGS__)
#define __CERISE_AV3(a, ...) __CERISE_AV_##a __CERISE_AV2(__VA_ARGS__)
#define __CERISE_AV4(a, ...) __CERISE_AV_##a __CERISE_AV3(__VA_ARGS__)
#define __CERISE_AV5(a, ...) __CERISE_AV_##a __CERISE_AV4(__VA_ARGS__)
#define __CERISE_AV6(a, ...) __CERISE_AV_##a __CERISE_AV5(__VA_ARGS__)
#define __CERISE_AV7(a, ...) __CERISE_AV_##a __CERISE_AV6(__VA_ARGS__)
#define __CERISE_AV8(a, ...) __CERISE_AV_##a __CERISE_AV7(__VA_ARGS__)
#define __CERISE_AV_PICK(_1, _2, _3, _4, _5, _6, _7, _8, NAME, ...) NAME
#define API_AVAILABLE(...) __CERISE_AV_PICK(__VA_ARGS__, __CERISE_AV8, __CERISE_AV7, __CERISE_AV6, __CERISE_AV5, __CERISE_AV4, __CERISE_AV3, __CERISE_AV2, __CERISE_AV1, ~)(__VA_ARGS__)
#define API_AVAILABLE_BEGIN(...)
#define API_AVAILABLE_END
#define API_UNAVAILABLE(...)
#define API_UNAVAILABLE_BEGIN(...)
#define API_UNAVAILABLE_END
#define API_DEPRECATED(...)
#define API_DEPRECATED_WITH_REPLACEMENT(...)
#define API_DEPRECATED_BEGIN(...)
#define API_DEPRECATED_END
#define API_OBSOLETED(...)
#define SPI_AVAILABLE(...)
#define SPI_DEPRECATED(...)
#define SPI_DEPRECATED_WITH_REPLACEMENT(...)

#define NS_AVAILABLE(m, i)
#define NS_AVAILABLE_MAC(m)
#define NS_AVAILABLE_IOS(v)
#define NS_DEPRECATED(...)
#define NS_DEPRECATED_MAC(...)
#define NS_DEPRECATED_IOS(...)
#define NS_DEPRECATED_WITH_REPLACEMENT_MAC(...)
#define NS_ENUM_AVAILABLE(m, i)
#define NS_ENUM_AVAILABLE_MAC(m)
#define NS_ENUM_AVAILABLE_IOS(v)
#define NS_ENUM_DEPRECATED(...)
#define NS_ENUM_DEPRECATED_MAC(...)
#define NS_ENUM_DEPRECATED_IOS(...)
#define NS_CLASS_AVAILABLE(m, i)
#define NS_CLASS_AVAILABLE_IOS(v)
#define NS_CLASS_AVAILABLE_MAC(m)
#define NS_CLASS_DEPRECATED(...)
#define NS_CLASS_DEPRECATED_IOS(...)
#define NS_EXTENSION_UNAVAILABLE(m) __attribute__((availability(ios_app_extension, unavailable, message = m)))
#define NS_EXTENSION_UNAVAILABLE_IOS(m) NS_EXTENSION_UNAVAILABLE(m)
#define NS_EXTENSION_UNAVAILABLE_MAC(m)
#define NS_SWIFT_NAME(n) __attribute__((swift_name(#n)))
#define NS_SWIFT_UNAVAILABLE(m) __attribute__((availability(swift, unavailable, message = m)))
#define NS_SWIFT_UNAVAILABLE_FROM_ASYNC(m) __attribute__((__swift_attr__("@_unavailableFromAsync(message: \"" m "\")")))
#define NS_REFINED_FOR_SWIFT __attribute__((swift_private))
#define NS_SWIFT_UI_ACTOR __attribute__((swift_attr("@UIActor")))
#define NS_SWIFT_SENDABLE __attribute__((swift_attr("@Sendable")))
#define NS_SWIFT_NONSENDABLE __attribute__((swift_attr("@_nonSendable")))
#define NS_SWIFT_NONISOLATED __attribute__((swift_attr("nonisolated")))
#define NS_SWIFT_NONISOLATED_UNSAFE __attribute__((swift_attr("nonisolated(unsafe)")))
#define NS_SWIFT_ASYNC(i) __attribute__((swift_async(not_swift_private, i)))
#define NS_SWIFT_ASYNC_NAME(n) __attribute__((swift_async_name(#n)))
#define NS_SWIFT_ASYNC_THROWS_ON_FALSE(i) __attribute__((swift_async_error(zero_argument, i)))
#define NS_SWIFT_DISABLE_ASYNC __attribute__((swift_async(none)))
#define NS_SWIFT_NOTHROW __attribute__((swift_error(none)))
#define NS_SWIFT_BRIDGED_TYPEDEF __attribute__((swift_bridged_typedef))
#endif
