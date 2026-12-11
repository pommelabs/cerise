//! Translates compiled Metal shaders into portable GPU shaders.
//!
//! iOS apps ship their Metal shaders compiled to AIR, an LLVM bitcode
//! dialect, inside `.metallib` files. This crate reads those modules and
//! turns each shader function into a [`naga::Module`], which wgpu can run
//! on Vulkan, DirectX 12, Metal or OpenGL, or which can be written out as
//! WGSL. It works only from the bytes apps ship, with no Apple tools.
//!
//! ```no_run
//! let bytes = std::fs::read("default.metallib").unwrap();
//! let library = cerise_air::Library::parse(&bytes).unwrap();
//! for (name, stage) in library.functions() {
//!     let shader = library.translate(&name, &Default::default()).unwrap();
//!     println!("{name} ({stage:?}):\n{}", shader.wgsl().unwrap());
//! }
//! ```

pub mod air;
pub mod bitcode;
mod cfg;
pub mod glsl;
pub mod interp;
pub mod ir;
mod lower;
pub mod metallib;

use std::collections::HashMap;

pub use air::Stage;
pub use lower::{
    ConstantValue, KernelLayout, Resource, ResourceKind, DISPATCH_BINDING, SAMPLER_BINDING,
    TEXTURE_BINDING,
};
pub use naga;

#[derive(Debug)]
pub enum Error {
    /// The bytes are not a module this crate can read.
    Read(String),
    /// No function of that name.
    NoFunction(String),
    /// The shader uses something this crate can't translate yet.
    Unsupported(String),
    /// The translation is not a valid shader (a bug in this crate).
    Invalid(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Read(e) => write!(f, "can't read shader: {e}"),
            Error::NoFunction(n) => write!(f, "no shader function {n}"),
            Error::Unsupported(e) => write!(f, "unsupported: {e}"),
            Error::Invalid(e) => write!(f, "invalid translation: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// The shader functions of a metallib (or of one bitcode module).
pub struct Library {
    pub modules: Vec<ir::Module>,
}

/// One translated shader function.
pub struct Shader {
    pub module: naga::Module,
    pub entry_point: String,
    pub stage: Stage,
    /// The buffers, textures and samplers it uses, and where they are bound.
    pub resources: Vec<Resource>,
}

impl Library {
    /// Reads a metallib, or a single bitcode module.
    pub fn parse(bytes: &[u8]) -> Result<Library, Error> {
        let mut parts = metallib::modules(bytes);
        if parts.is_empty() {
            parts.push(bytes);
        }
        let modules = parts
            .into_iter()
            .map(|b| bitcode::read(b).map_err(|e| Error::Read(e.0)))
            .collect::<Result<_, _>>()?;
        Ok(Library { modules })
    }

    /// The shader functions, with their stages.
    pub fn functions(&self) -> Vec<(String, Stage)> {
        self.modules
            .iter()
            .flat_map(air::entry_points)
            .map(|e| (e.name, e.stage))
            .collect()
    }

    /// The module defining the function called `name`, and the
    /// function's entry point description.
    pub fn entry(&self, name: &str) -> Option<(&ir::Module, air::EntryPoint)> {
        self.modules.iter().find_map(|m| {
            air::entry_points(m)
                .into_iter()
                .find(|e| e.name == name)
                .map(|e| (m, e))
        })
    }

    /// Translates the function called `name`, with the function constants
    /// a pipeline gives it (by index).
    pub fn translate(
        &self,
        name: &str,
        constants: &HashMap<u32, ConstantValue>,
    ) -> Result<Shader, Error> {
        self.translate_with(name, constants, None)
    }

    /// Translates the kernel called `name` for dispatches with `layout`.
    pub fn translate_kernel(
        &self,
        name: &str,
        constants: &HashMap<u32, ConstantValue>,
        layout: &KernelLayout,
    ) -> Result<Shader, Error> {
        self.translate_with(name, constants, Some(layout))
    }

    fn translate_with(
        &self,
        name: &str,
        constants: &HashMap<u32, ConstantValue>,
        layout: Option<&KernelLayout>,
    ) -> Result<Shader, Error> {
        for m in &self.modules {
            if let Some(entry) = air::entry_points(m).into_iter().find(|e| e.name == name) {
                let mut lower = lower::Lower::new(m, constants);
                if let Some(layout) = layout {
                    lower = lower.with_kernel(layout);
                }
                let lowered = lower.entry(&entry).map_err(|e| Error::Unsupported(e.0))?;
                return Ok(Shader {
                    module: lowered.module,
                    entry_point: lowered.entry_point,
                    stage: lowered.stage,
                    resources: lowered.resources,
                });
            }
        }
        Err(Error::NoFunction(name.to_string()))
    }
}

impl Shader {
    /// Checks the translation with naga's validator.
    pub fn validate(&self) -> Result<naga::valid::ModuleInfo, Error> {
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            // What the host's GPU can do is the host's to check.
            naga::valid::Capabilities::all(),
        )
        .validate(&self.module)
        .map_err(|e| Error::Invalid(format!("{:?}", e.into_inner())))
    }

    /// The shader as WGSL source.
    pub fn wgsl(&self) -> Result<String, Error> {
        let info = self.validate()?;
        naga::back::wgsl::write_string(&self.module, &info, naga::back::wgsl::WriterFlags::empty())
            .map_err(|e| Error::Invalid(e.to_string()))
    }
}
