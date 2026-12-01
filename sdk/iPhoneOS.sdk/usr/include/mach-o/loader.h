/* cerise: Mach-O headers and the load commands runtimes walk. */
#ifndef _CERISE_MACH_O_LOADER_H_
#define _CERISE_MACH_O_LOADER_H_
#include <stdint.h>
#include <mach/machine.h>

struct mach_header {
	uint32_t magic;
	cpu_type_t cputype;
	cpu_subtype_t cpusubtype;
	uint32_t filetype;
	uint32_t ncmds;
	uint32_t sizeofcmds;
	uint32_t flags;
};
struct mach_header_64 {
	uint32_t magic;
	cpu_type_t cputype;
	cpu_subtype_t cpusubtype;
	uint32_t filetype;
	uint32_t ncmds;
	uint32_t sizeofcmds;
	uint32_t flags;
	uint32_t reserved;
};
struct load_command {
	uint32_t cmd;
	uint32_t cmdsize;
};
struct segment_command {
	uint32_t cmd;
	uint32_t cmdsize;
	char segname[16];
	uint32_t vmaddr;
	uint32_t vmsize;
	uint32_t fileoff;
	uint32_t filesize;
	int maxprot;
	int initprot;
	uint32_t nsects;
	uint32_t flags;
};
struct segment_command_64 {
	uint32_t cmd;
	uint32_t cmdsize;
	char segname[16];
	uint64_t vmaddr;
	uint64_t vmsize;
	uint64_t fileoff;
	uint64_t filesize;
	int maxprot;
	int initprot;
	uint32_t nsects;
	uint32_t flags;
};
struct section {
	char sectname[16];
	char segname[16];
	uint32_t addr;
	uint32_t size;
	uint32_t offset;
	uint32_t align;
	uint32_t reloff;
	uint32_t nreloc;
	uint32_t flags;
	uint32_t reserved1;
	uint32_t reserved2;
};
struct section_64 {
	char sectname[16];
	char segname[16];
	uint64_t addr;
	uint64_t size;
	uint32_t offset;
	uint32_t align;
	uint32_t reloff;
	uint32_t nreloc;
	uint32_t flags;
	uint32_t reserved1;
	uint32_t reserved2;
	uint32_t reserved3;
};
struct uuid_command {
	uint32_t cmd;
	uint32_t cmdsize;
	uint8_t uuid[16];
};
#define MH_MAGIC 0xfeedfaceU
#define MH_MAGIC_64 0xfeedfacfU
#define MH_CIGAM 0xcefaedfeU
#define MH_CIGAM_64 0xcffaedfeU
#define MH_EXECUTE 2
#define MH_DYLIB 6
#define MH_BUNDLE 8
#define LC_SEGMENT 1
#define LC_SEGMENT_64 25
#define LC_SYMTAB 2
#define LC_UUID 27
#define LC_ID_DYLIB 13
#define LC_LOAD_DYLIB 12
#define LC_REQ_DYLD 0x80000000U
#define LC_MAIN 0x80000028U
#define LC_BUILD_VERSION 50
#define LC_CODE_SIGNATURE 29
#define LC_FUNCTION_STARTS 38
#endif
