//! What a shader's metadata says about its entry point: its stage, what
//! each argument is bound to, and where each output goes. Learned from the
//! named metadata (`air.vertex`, `air.fragment`, `air.kernel`) in shipped
//! metallibs.

use std::collections::HashMap;

use crate::ir::{Md, MdId, Module};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Vertex,
    Fragment,
    Kernel,
}

/// How a kernel may use a texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
    Sample,
    Read,
    Write,
    ReadWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Perspective,
    Linear,
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sampling {
    Center,
    Centroid,
    Sample,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// A buffer at a Metal buffer index, with the fields of the struct
    /// it holds when the metadata describes them.
    /// `space` is its address space: 1 device, 2 constant, 3 threadgroup
    /// (memory the encoder sizes, at threadgroup index `slot`).
    Buffer {
        slot: u32,
        writable: bool,
        space: u32,
        fields: Vec<Field>,
    },
    /// A texture at a Metal texture index; `ty` is how the source spelled
    /// its type, such as `texture2d<half, sample>`.
    Texture {
        slot: u32,
        ty: String,
        write: bool,
        access: Access,
    },
    Sampler {
        slot: u32,
    },
    /// A vertex attribute.
    VertexInput {
        location: u32,
    },
    /// A value from the vertex stage.
    Varying {
        location: u32,
        interpolation: Interpolation,
        sampling: Sampling,
    },
    Position,
    FrontFacing,
    VertexId,
    InstanceId,
    SampleId,
    PointCoord,
    ThreadPositionInGrid,
    ThreadPositionInThreadgroup,
    ThreadgroupPositionInGrid,
    ThreadsPerGrid,
    ThreadsPerThreadgroup,
    ThreadgroupsPerGrid,
    ThreadIndexInThreadgroup,
    ThreadIndexInSimdgroup,
    ThreadsPerSimdgroup,
    SimdgroupIndexInThreadgroup,
    SimdgroupsPerThreadgroup,
    /// What a render target holds now (framebuffer fetch).
    RenderTargetInput {
        index: u32,
    },
    Other(String),
}

/// A field of a buffer's struct: its byte offset and size, how many
/// elements (0 when not an array), its type's name and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub offset: u32,
    pub size: u32,
    pub count: u32,
    pub ty: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    Position,
    Varying {
        location: u32,
        interpolation: Interpolation,
        sampling: Sampling,
    },
    RenderTarget {
        index: u32,
    },
    Depth,
    PointSize,
    Other(String),
}

#[derive(Clone, Debug)]
pub struct EntryPoint {
    pub function: usize,
    pub name: String,
    pub stage: Stage,
    /// By argument number.
    pub args: Vec<Arg>,
    /// In the order of the returned struct's fields.
    pub outputs: Vec<Output>,
}

/// A function constant: a global the pipeline fills in.
#[derive(Clone, Debug)]
pub struct FunctionConstant {
    pub global: usize,
    pub name: String,
    pub index: u32,
    pub ty: String,
}

fn user_location(s: &str) -> Option<u32> {
    s.strip_prefix("user(locn")?.strip_suffix(')')?.parse().ok()
}

/// The locations of a module's varyings.
///
/// `[[user(locnN)]]` names its location. Other varyings are linked by
/// name: Apple's compiler names an unattributed member
/// `generated(<length><member><mangled type>)`, and `[[user(name)]]` names
/// it outright. Those get locations after the numbered ones, in the order
/// the module's vertex functions output them and then the order its
/// fragment functions take any others, so a vertex function's outputs and
/// a fragment function's inputs with the same names meet.
struct Varyings {
    next: u32,
    named: HashMap<String, u32>,
}

impl Varyings {
    fn new(m: &Module) -> Varyings {
        // Past the highest numbered location any of the module's strings
        // names.
        let next = m
            .metadata
            .iter()
            .filter_map(|md| match md {
                Md::String(s) => user_location(s),
                _ => None,
            })
            .max()
            .map_or(0, |n| n + 1);
        Varyings {
            next,
            named: HashMap::new(),
        }
    }

    fn location(&mut self, name: &str) -> Option<u32> {
        if let Some(n) = user_location(name) {
            return Some(n);
        }
        if !(name.starts_with("generated(") || name.starts_with("user(")) {
            return None;
        }
        if let Some(&n) = self.named.get(name) {
            return Some(n);
        }
        let n = self.next;
        self.next += 1;
        self.named.insert(name.to_string(), n);
        Some(n)
    }
}

/// The strings and integers of a metadata node, in order.
#[derive(Debug)]
enum Item<'a> {
    Str(&'a str),
    Int(i128),
    Other,
}

fn items<'a>(m: &'a Module, node: &[Option<MdId>]) -> Vec<Item<'a>> {
    node.iter()
        .map(|&id| match id.and_then(|i| m.metadata.get(i)) {
            Some(Md::String(s)) => Item::Str(s),
            Some(Md::Value(..)) => m.md_int(id).map(Item::Int).unwrap_or(Item::Other),
            _ => Item::Other,
        })
        .collect()
}

fn interpolation(it: &[Item]) -> (Interpolation, Sampling) {
    let mut i = Interpolation::Perspective;
    let mut s = Sampling::Center;
    for x in it {
        if let Item::Str(t) = x {
            match *t {
                "air.no_perspective" => i = Interpolation::Linear,
                "air.flat" => i = Interpolation::Flat,
                "air.centroid" => s = Sampling::Centroid,
                "air.sample" => s = Sampling::Sample,
                _ => {}
            }
        }
    }
    (i, s)
}

/// The integer after `key`.
fn after(it: &[Item], key: &str) -> Option<i128> {
    let at = it
        .iter()
        .position(|x| matches!(x, Item::Str(s) if *s == key))?;
    match it.get(at + 1)? {
        Item::Int(i) => Some(*i),
        _ => None,
    }
}

fn has(it: &[Item], key: &str) -> bool {
    it.iter().any(|x| matches!(x, Item::Str(s) if *s == key))
}

fn string_after<'a>(it: &[Item<'a>], key: &str) -> Option<&'a str> {
    let at = it
        .iter()
        .position(|x| matches!(x, Item::Str(s) if *s == key))?;
    match it.get(at + 1)? {
        Item::Str(s) => Some(s),
        _ => None,
    }
}

fn fields(m: &Module, node: &[Option<MdId>]) -> Vec<Field> {
    let it = items(m, node);
    it.chunks(5)
        .filter_map(|c| match c {
            [Item::Int(offset), Item::Int(size), Item::Int(count), Item::Str(ty), Item::Str(name)] => {
                Some(Field {
                    offset: *offset as u32,
                    size: *size as u32,
                    count: *count as u32,
                    ty: ty.to_string(),
                    name: name.to_string(),
                })
            }
            _ => None,
        })
        .collect()
}

fn arg(m: &Module, node: &[Option<MdId>], names: &mut Varyings) -> Arg {
    let it = &items(m, node)[..];
    let kind = match it.get(1) {
        Some(Item::Str(s)) => *s,
        _ => return Arg::Other(String::new()),
    };
    let slot = after(it, "air.location_index").unwrap_or(0) as u32;
    match kind {
        "air.buffer" => {
            let info = it
                .iter()
                .position(|x| matches!(x, Item::Str("air.struct_type_info")))
                .and_then(|at| node.get(at + 1).copied())
                .and_then(|n| m.md_node(n));
            Arg::Buffer {
                slot,
                writable: has(it, "air.read_write") || has(it, "air.write"),
                space: after(it, "air.address_space").unwrap_or(1) as u32,
                fields: info.map(|n| fields(m, n)).unwrap_or_default(),
            }
        }
        "air.texture" => Arg::Texture {
            slot,
            ty: string_after(it, "air.arg_type_name")
                .unwrap_or("")
                .to_string(),
            write: has(it, "air.write") || has(it, "air.read_write"),
            access: if has(it, "air.read_write") {
                Access::ReadWrite
            } else if has(it, "air.write") {
                Access::Write
            } else if has(it, "air.read") {
                Access::Read
            } else {
                Access::Sample
            },
        },
        "air.sampler" => Arg::Sampler { slot },
        "air.vertex_input" => Arg::VertexInput { location: slot },
        "air.fragment_input" => {
            let location = match it.get(2) {
                Some(Item::Str(s)) => names.location(s),
                _ => None,
            };
            let (interpolation, sampling) = interpolation(it);
            match location {
                Some(location) => Arg::Varying {
                    location,
                    interpolation,
                    sampling,
                },
                None => Arg::Other(kind.to_string()),
            }
        }
        "air.position" => Arg::Position,
        "air.front_facing" => Arg::FrontFacing,
        "air.vertex_id" => Arg::VertexId,
        "air.instance_id" => Arg::InstanceId,
        "air.sample_id" => Arg::SampleId,
        "air.point_coord" => Arg::PointCoord,
        "air.thread_position_in_grid" => Arg::ThreadPositionInGrid,
        "air.thread_position_in_threadgroup" => Arg::ThreadPositionInThreadgroup,
        "air.threadgroup_position_in_grid" => Arg::ThreadgroupPositionInGrid,
        "air.threads_per_grid" => Arg::ThreadsPerGrid,
        "air.threads_per_threadgroup" => Arg::ThreadsPerThreadgroup,
        "air.threadgroups_per_grid" => Arg::ThreadgroupsPerGrid,
        "air.thread_index_in_threadgroup" => Arg::ThreadIndexInThreadgroup,
        "air.thread_index_in_simdgroup" => Arg::ThreadIndexInSimdgroup,
        "air.threads_per_simdgroup" => Arg::ThreadsPerSimdgroup,
        "air.simdgroup_index_in_threadgroup" => Arg::SimdgroupIndexInThreadgroup,
        "air.simdgroups_per_threadgroup" => Arg::SimdgroupsPerThreadgroup,
        "air.render_target" => Arg::RenderTargetInput {
            index: match it.get(2) {
                Some(Item::Int(i)) => *i as u32,
                _ => 0,
            },
        },
        other => Arg::Other(other.to_string()),
    }
}

fn output(it: &[Item], names: &mut Varyings) -> Output {
    let kind = match it.first() {
        Some(Item::Str(s)) => *s,
        _ => return Output::Other(String::new()),
    };
    match kind {
        "air.position" => Output::Position,
        "air.vertex_output" => {
            let location = match it.get(1) {
                Some(Item::Str(s)) => names.location(s),
                _ => None,
            };
            let (interpolation, sampling) = interpolation(it);
            match location {
                Some(location) => Output::Varying {
                    location,
                    interpolation,
                    sampling,
                },
                None => Output::Other(kind.to_string()),
            }
        }
        "air.render_target" => Output::RenderTarget {
            index: match it.get(1) {
                Some(Item::Int(i)) => *i as u32,
                _ => 0,
            },
        },
        "air.depth" => Output::Depth,
        "air.point_size" => Output::PointSize,
        other => Output::Other(other.to_string()),
    }
}

/// The module's shader entry points.
pub fn entry_points(m: &Module) -> Vec<EntryPoint> {
    let mut out = Vec::new();
    let mut names = Varyings::new(m);
    for (key, stage) in [
        ("air.vertex", Stage::Vertex),
        ("air.fragment", Stage::Fragment),
        ("air.kernel", Stage::Kernel),
    ] {
        for &node in m.named_metadata.get(key).map(Vec::as_slice).unwrap_or(&[]) {
            let Some(n) = m.md_node(Some(node)) else {
                continue;
            };
            let Some(function) = m.md_function(n.first().copied().flatten()) else {
                continue;
            };
            // Vertex and fragment: [fn, outputs, args]; kernels: [fn, {},
            // args].
            let outputs = n
                .get(1)
                .and_then(|&o| m.md_node(o))
                .map(|list| {
                    list.iter()
                        .map(|&o| output(&items(m, m.md_node(o).unwrap_or(&[])), &mut names))
                        .collect()
                })
                .unwrap_or_default();
            let args = n
                .get(2)
                .and_then(|&a| m.md_node(a))
                .map(|list| {
                    list.iter()
                        .map(|&a| arg(m, m.md_node(a).unwrap_or(&[]), &mut names))
                        .collect()
                })
                .unwrap_or_default();
            out.push(EntryPoint {
                function,
                name: m.functions[function].name.clone(),
                stage,
                args,
                outputs,
            });
        }
    }
    out
}

/// The module's function constants.
pub fn function_constants(m: &Module) -> Vec<FunctionConstant> {
    let mut out = Vec::new();
    for &node in m
        .named_metadata
        .get("air.function_constants")
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let Some(n) = m.md_node(Some(node)) else {
            continue;
        };
        let global = match n.first().copied().flatten().and_then(|i| m.metadata.get(i)) {
            Some(Md::Value(_, v)) => match m.values.get(*v) {
                Some(crate::ir::Value::Global(g)) => *g,
                _ => continue,
            },
            _ => continue,
        };
        let it = items(m, n);
        let ty = match it.get(1) {
            Some(Item::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let name = match it.get(2) {
            Some(Item::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let index = match it.get(3) {
            Some(Item::Int(i)) => *i as u32,
            _ => 0,
        };
        out.push(FunctionConstant {
            global,
            name,
            index,
            ty,
        });
    }
    out
}
