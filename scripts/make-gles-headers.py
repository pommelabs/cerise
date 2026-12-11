#!/usr/bin/env python3
"""Write OpenGLES.framework's GL headers and link stub from the Khronos
Group's OpenGL API registry (gl.xml, Apache-2.0):

    curl -LO https://raw.githubusercontent.com/KhronosGroup/OpenGL-Registry/main/xml/gl.xml
    scripts/make-gles-headers.py gl.xml

It writes ES1/gl.h and ES1/glext.h (OpenGL ES 1.1), ES2/gl.h and
ES2/glext.h (OpenGL ES 2.0), ES3/gl.h and ES3/glext.h (OpenGL ES 3.0),
each with the extensions iOS reports for that API, and lists every
function in OpenGLES.tbd. Run scripts/make-simulator-sdk.sh afterwards.
"""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAMEWORK = ROOT / "sdk/iPhoneOS.sdk/System/Library/Frameworks/OpenGLES.framework"

# The extensions iOS's OpenGL ES implementations report, by API, and the
# iOS version each arrived in (None: from the start).
ES1_EXTENSIONS = {
    "GL_APPLE_copy_texture_levels": "6.0",
    "GL_APPLE_framebuffer_multisample": "4.0",
    "GL_APPLE_sync": "6.0",
    "GL_APPLE_texture_2D_limited_npot": None,
    "GL_APPLE_texture_format_BGRA8888": None,
    "GL_APPLE_texture_max_level": None,
    "GL_EXT_blend_minmax": None,
    "GL_EXT_debug_label": "5.0",
    "GL_EXT_debug_marker": "5.0",
    "GL_EXT_discard_framebuffer": "4.0",
    "GL_EXT_map_buffer_range": "6.0",
    "GL_EXT_read_format_bgra": None,
    "GL_EXT_texture_filter_anisotropic": None,
    "GL_EXT_texture_lod_bias": None,
    "GL_EXT_texture_storage": "5.0",
    "GL_IMG_read_format": None,
    "GL_IMG_texture_compression_pvrtc": None,
    "GL_OES_blend_equation_separate": None,
    "GL_OES_blend_func_separate": None,
    "GL_OES_blend_subtract": None,
    "GL_OES_compressed_paletted_texture": None,
    "GL_OES_depth24": None,
    "GL_OES_draw_texture": None,
    "GL_OES_element_index_uint": None,
    "GL_OES_fbo_render_mipmap": None,
    "GL_OES_framebuffer_object": None,
    "GL_OES_mapbuffer": None,
    "GL_OES_matrix_palette": None,
    "GL_OES_packed_depth_stencil": None,
    "GL_OES_point_size_array": None,
    "GL_OES_point_sprite": None,
    "GL_OES_read_format": None,
    "GL_OES_rgb8_rgba8": None,
    "GL_OES_stencil8": None,
    "GL_OES_stencil_wrap": None,
    "GL_OES_texture_mirrored_repeat": None,
    "GL_OES_vertex_array_object": "4.0",
}

ES2_EXTENSIONS = {
    "GL_APPLE_clip_distance": "8.0",
    "GL_APPLE_color_buffer_packed_float": "8.0",
    "GL_APPLE_copy_texture_levels": "6.0",
    "GL_APPLE_framebuffer_multisample": "4.0",
    "GL_APPLE_rgb_422": "5.0",
    "GL_APPLE_sync": "6.0",
    "GL_APPLE_texture_format_BGRA8888": None,
    "GL_APPLE_texture_max_level": None,
    "GL_APPLE_texture_packed_float": "8.0",
    "GL_EXT_blend_minmax": None,
    "GL_EXT_color_buffer_half_float": "5.0",
    "GL_EXT_debug_label": "5.0",
    "GL_EXT_debug_marker": "5.0",
    "GL_EXT_discard_framebuffer": "4.0",
    "GL_EXT_draw_instanced": "7.0",
    "GL_EXT_instanced_arrays": "7.0",
    "GL_EXT_map_buffer_range": "6.0",
    "GL_EXT_occlusion_query_boolean": "5.0",
    "GL_EXT_pvrtc_sRGB": "7.0",
    "GL_EXT_read_format_bgra": None,
    "GL_EXT_separate_shader_objects": "5.0",
    "GL_EXT_shader_framebuffer_fetch": "6.0",
    "GL_EXT_shader_texture_lod": "5.0",
    "GL_EXT_shadow_samplers": "5.0",
    "GL_EXT_sRGB": "7.0",
    "GL_EXT_texture_filter_anisotropic": None,
    "GL_EXT_texture_rg": "5.0",
    "GL_EXT_texture_storage": "5.0",
    "GL_IMG_read_format": None,
    "GL_IMG_texture_compression_pvrtc": None,
    "GL_OES_depth24": None,
    "GL_OES_depth_texture": "5.0",
    "GL_OES_element_index_uint": None,
    "GL_OES_fbo_render_mipmap": None,
    "GL_OES_mapbuffer": None,
    "GL_OES_packed_depth_stencil": None,
    "GL_OES_rgb8_rgba8": None,
    "GL_OES_standard_derivatives": None,
    "GL_OES_texture_float": "5.0",
    "GL_OES_texture_half_float": "5.0",
    "GL_OES_texture_half_float_linear": "5.0",
    "GL_OES_vertex_array_object": "4.0",
}

ES3_EXTENSIONS = {
    "GL_APPLE_clip_distance": "8.0",
    "GL_APPLE_color_buffer_packed_float": "8.0",
    "GL_APPLE_copy_texture_levels": "7.0",
    "GL_APPLE_rgb_422": "7.0",
    "GL_APPLE_texture_format_BGRA8888": "7.0",
    "GL_EXT_color_buffer_half_float": "7.0",
    "GL_EXT_debug_label": "7.0",
    "GL_EXT_debug_marker": "7.0",
    "GL_EXT_pvrtc_sRGB": "7.0",
    "GL_EXT_read_format_bgra": "7.0",
    "GL_EXT_separate_shader_objects": "7.0",
    "GL_EXT_shader_framebuffer_fetch": "7.0",
    "GL_EXT_shader_texture_lod": "7.0",
    "GL_EXT_shadow_samplers": "7.0",
    "GL_EXT_texture_filter_anisotropic": "7.0",
    "GL_IMG_read_format": "7.0",
    "GL_IMG_texture_compression_pvrtc": "7.0",
}

TYPES = """\
#include <stdint.h>
#include <stddef.h>
typedef uint32_t GLbitfield;
typedef uint8_t GLboolean;
typedef int8_t GLbyte;
typedef float GLclampf;
typedef uint32_t GLenum;
typedef float GLfloat;
typedef int32_t GLint;
typedef int16_t GLshort;
typedef int32_t GLsizei;
typedef uint8_t GLubyte;
typedef uint32_t GLuint;
typedef uint16_t GLushort;
typedef void GLvoid;
typedef char GLchar;
typedef int32_t GLfixed;
typedef int32_t GLclampx;
typedef intptr_t GLintptr;
typedef intptr_t GLsizeiptr;
typedef uint16_t GLhalf;
typedef int64_t GLint64;
typedef uint64_t GLuint64;
typedef struct __GLsync *GLsync;
typedef void *GLeglImageOES;
"""

API_MACRO = """\
#ifndef GL_API
#ifdef __cplusplus
#define GL_API extern "C" __attribute__((visibility("default")))
#else
#define GL_API extern __attribute__((visibility("default")))
#endif
#endif
#ifndef GL_APIENTRY
#define GL_APIENTRY
#endif
"""


class Registry:
    def __init__(self, path):
        root = ET.parse(path).getroot()
        self.enums = {}
        for group in root.iter("enums"):
            for e in group.findall("enum"):
                api = e.get("api")
                name = e.get("name")
                if api not in (None, "gles1", "gles2") and name in self.enums:
                    continue
                self.enums.setdefault(name, e.get("value"))
                if api in ("gles1", "gles2"):
                    self.enums[name] = e.get("value")
        self.commands = {}
        for c in root.find("commands").findall("command"):
            proto = c.find("proto")
            name = proto.find("name").text
            ret = "".join(proto.itertext())[: -len(name)].strip()
            params = []
            for p in c.findall("param"):
                if p.get("api") not in (None, "gles1", "gles2"):
                    continue
                params.append(" ".join("".join(p.itertext()).split()))
            self.commands.setdefault(name, (ret, params))
        self.features = {}
        for f in root.findall("feature"):
            key = (f.get("api"), f.get("number"))
            enums, commands = [], []
            for req in f.findall("require"):
                if req.get("profile") not in (None, "common"):
                    continue
                enums += [e.get("name") for e in req.findall("enum")]
                commands += [c.get("name") for c in req.findall("command")]
            self.features[key] = (enums, commands)
        self.extensions = {}
        for x in root.find("extensions").findall("extension"):
            per_api = {}
            for api in ("gles1", "gles2"):
                if api not in (x.get("supported") or "").split("|"):
                    continue
                enums, commands = [], []
                for req in x.findall("require"):
                    if req.get("api") not in (None, api):
                        continue
                    enums += [e.get("name") for e in req.findall("enum")]
                    commands += [c.get("name") for c in req.findall("command")]
                per_api[api] = (enums, commands)
            self.extensions[x.get("name")] = per_api

    def prototype(self, name, since=None):
        ret, params = self.commands[name]
        args = ", ".join(params) if params else "void"
        tag = f" API_AVAILABLE(ios({since}))" if since else ""
        return f"GL_API {ret} {name}({args}){tag};"


def unique(xs):
    seen = set()
    out = []
    for x in xs:
        if x not in seen:
            seen.add(x)
            out.append(x)
    return out


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def core_header(reg, guard, title, features):
    """features: (api, number, since)."""
    enums, commands = [], []
    since_of = {}
    for api, number, since in features:
        e, c = reg.features[(api, number)]
        enums += e
        for name in c:
            since_of.setdefault(name, since)
        commands += c
    enums = unique(enums)
    commands = sorted(unique(commands))
    lines = [
        f"/* cerise: {title}, generated by scripts/make-gles-headers.py from the",
        "   Khronos Group's OpenGL API registry (gl.xml, Apache-2.0). */",
        f"#ifndef {guard}",
        f"#define {guard}",
        "#include <OpenGLES/gltypes.h>",
        "#include <OpenGLES/OpenGLESAvailability.h>",
        API_MACRO.rstrip(),
    ]
    for api, number, _ in features:
        tag = "GL_VERSION_ES_CM_1_0" if api == "gles1" else f"GL_ES_VERSION_{number.replace('.', '_')}"
        lines.append(f"#define {tag} 1")
        if api == "gles1":
            lines.append("#define GL_OES_VERSION_1_0 1")
            lines.append("#define GL_OES_VERSION_1_1 1")
    for e in enums:
        if e in reg.enums:
            lines.append(f"#ifndef {e}\n#define {e} {reg.enums[e]}\n#endif")
    for c in commands:
        lines.append(reg.prototype(c, since_of.get(c)))
    lines.append("#endif")
    return "\n".join(lines) + "\n", commands


def ext_header(reg, guard, title, api, extensions, include, core_commands):
    lines = [
        f"/* cerise: {title}, generated by scripts/make-gles-headers.py from the",
        "   Khronos Group's OpenGL API registry (gl.xml, Apache-2.0). */",
        f"#ifndef {guard}",
        f"#define {guard}",
        f"#include <{include}>",
    ]
    commands = []
    for name, since in extensions.items():
        if api not in reg.extensions.get(name, {}):
            continue
        enums, cmds = reg.extensions[name][api]
        lines.append(f"#define {name} 1")
        for e in unique(enums):
            if e in reg.enums:
                lines.append(f"#ifndef {e}\n#define {e} {reg.enums[e]}\n#endif")
        for c in unique(cmds):
            if c in core_commands or c in commands or c not in reg.commands:
                continue
            lines.append(reg.prototype(c, since))
            commands.append(c)
    lines.append("#endif")
    return "\n".join(lines) + "\n", commands


def update_tbd(symbols):
    tbd = FRAMEWORK / "OpenGLES.tbd"
    text = tbd.read_text()
    m = re.search(r"symbols:\s+\[(.*?)\]", text, re.S)
    old = [s.strip() for s in m.group(1).replace("\n", " ").split(",") if s.strip()]
    keep = [s for s in old if not s.startswith("_gl")]
    allsyms = sorted(set(keep) | {"_" + s for s in symbols})
    # Wrap as export-c-symbols.py does.
    out, line = [], ""
    for s in allsyms:
        piece = s + ", "
        if len(line) + len(piece) > 76 and line:
            out.append(line.rstrip())
            line = ""
        line += piece
    out.append(line.rstrip().rstrip(","))
    body = ("\n" + " " * 23).join(out)
    text = text[: m.start(1)] + " " + body + " " + text[m.end(1):]
    tbd.write_text(text)


def main():
    reg = Registry(sys.argv[1])
    headers = FRAMEWORK / "Headers"
    write(
        headers / "gltypes.h",
        "/* cerise: OpenGL ES scalar types (OpenGL ES 3.0 specification, table 2.2). */\n"
        "#ifndef __CERISE_GLTYPES__\n#define __CERISE_GLTYPES__\n"
        + TYPES
        + "#endif\n",
    )
    write(
        headers / "ES3/gltypes.h",
        "/* cerise: the OpenGL ES types, where the ES 3 headers find them. */\n"
        "#include <OpenGLES/gltypes.h>\n",
    )
    all_commands = []
    es1, c1 = core_header(reg, "__gl_es1_gl_h_", "OpenGL ES 1.1", [("gles1", "1.0", None)])
    write(headers / "ES1/gl.h", es1)
    es1x, x1 = ext_header(reg, "__gl_es1_glext_h_", "OpenGL ES 1.1 extensions", "gles1", ES1_EXTENSIONS, "OpenGLES/ES1/gl.h", c1)
    write(headers / "ES1/glext.h", es1x)
    es2, c2 = core_header(reg, "__gl_es2_gl_h_", "OpenGL ES 2.0", [("gles2", "2.0", None)])
    write(headers / "ES2/gl.h", es2)
    es2x, x2 = ext_header(reg, "__gl_es2_glext_h_", "OpenGL ES 2.0 extensions", "gles2", ES2_EXTENSIONS, "OpenGLES/ES2/gl.h", c2)
    write(headers / "ES2/glext.h", es2x)
    es3, c3 = core_header(
        reg, "__gl_es3_gl_h_", "OpenGL ES 3.0", [("gles2", "2.0", None), ("gles2", "3.0", "7.0")]
    )
    write(headers / "ES3/gl.h", es3)
    es3x, x3 = ext_header(reg, "__gl_es3_glext_h_", "OpenGL ES 3.0 extensions", "gles2", ES3_EXTENSIONS, "OpenGLES/ES3/gl.h", c3)
    write(headers / "ES3/glext.h", es3x)
    all_commands = set(c1) | set(x1) | set(c2) | set(x2) | set(c3) | set(x3)
    # The OES framebuffer functions iOS exports beside ES 2's own.
    all_commands |= {c for c in reg.extensions["GL_OES_framebuffer_object"]["gles1"][1]}
    update_tbd(sorted(all_commands))
    print(f"{len(all_commands)} functions")


if __name__ == "__main__":
    main()
