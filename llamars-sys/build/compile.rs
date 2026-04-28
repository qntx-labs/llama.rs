//! Source-build path that drives upstream llama.cpp's CMake toolchain.
//!
//! This is the diagnostic-friendly fallback when prebuilt binaries are
//! unavailable for the target/backend or when bespoke ABI flags are required.
//! For most users, `download-binaries` is faster and avoids any C++ tooling
//! dependency.

use std::path::{Path, PathBuf};

use super::feature::{self, Backend};
use super::link::{LinkKind, LinkPlan};
use super::log;
use super::target::{Os, Target};
use super::vars;

const SUBMODULE_RELATIVE: &str = "llama.cpp";
const LLAMA_HEADER: &str = "include/llama.h";

const CORE_LIBS: &[&str] = &["llama", "ggml", "ggml-base", "ggml-cpu", "common"];
const APPLE_BLAS_LIBS: &[&str] = &["ggml-blas"];

pub fn run() -> Result<(), String> {
    let target = Target::from_cargo_env();
    let source_dir = locate_source_dir()?;
    let backend = feature::resolve_backend();
    log::info!(
        "source-build target={} backend={backend:?} source={}",
        target.triple,
        source_dir.display()
    );

    let dst = configure(&source_dir, backend, &target).build();
    let lib_dir = locate_lib_dir(&dst)?;

    let mut plan = LinkPlan::new();
    plan.search_dir(&lib_dir);

    for lib in CORE_LIBS {
        plan.lib(*lib, LinkKind::Static);
    }
    if matches!(backend, Backend::Metal) {
        for lib in APPLE_BLAS_LIBS {
            plan.lib(*lib, LinkKind::Static);
        }
    }
    add_backend_libs(&mut plan, backend, &target);
    plan.cxx_stdlib(&target);
    plan.apple_frameworks(&target);
    add_metal_frameworks(&mut plan, backend, &target);

    plan.emit();
    Ok(())
}

fn configure(source_dir: &Path, backend: Backend, target: &Target) -> cmake::Config {
    let mut config = cmake::Config::new(source_dir);
    config
        .profile("Release")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("LLAMA_BUILD_COMMON", "ON")
        .define("LLAMA_BUILD_EXAMPLES", "OFF")
        .define("LLAMA_BUILD_SERVER", "OFF")
        .define("LLAMA_BUILD_TESTS", "OFF")
        .define("LLAMA_BUILD_TOOLS", "OFF")
        .define("LLAMA_CURL", "OFF");

    if target.os == Os::Windows {
        config.define("CMAKE_POLICY_DEFAULT_CMP0091", "NEW");
    }

    match backend {
        Backend::Cpu => {}
        Backend::Cuda12 | Backend::Cuda13 => {
            config.define("GGML_CUDA", "ON");
        }
        Backend::Vulkan => {
            config.define("GGML_VULKAN", "ON");
        }
        Backend::Metal => {
            config
                .define("GGML_METAL", "ON")
                .define("GGML_BLAS", "ON")
                .define("GGML_BLAS_VENDOR", "Apple");
        }
        Backend::Rocm => {
            config.define("GGML_HIPBLAS", "ON");
        }
    }

    config
}

fn locate_lib_dir(dst: &Path) -> Result<PathBuf, String> {
    for candidate in [dst.join("lib"), dst.join("build"), dst.to_path_buf()] {
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "could not locate library output directory beneath `{}`",
        dst.display()
    ))
}

fn add_backend_libs(plan: &mut LinkPlan, backend: Backend, target: &Target) {
    match backend {
        Backend::Cpu => {}
        Backend::Cuda12 | Backend::Cuda13 => {
            plan.static_lib("ggml-cuda");
            for lib in ["cudart", "cublas", "cublasLt"] {
                plan.dylib(lib);
            }
            if let Some(cuda_lib) = locate_cuda_lib_dir(target) {
                plan.search_dir(&cuda_lib);
            }
        }
        Backend::Vulkan => {
            plan.static_lib("ggml-vulkan");
            plan.dylib(if target.os == Os::Windows {
                "vulkan-1"
            } else {
                "vulkan"
            });
        }
        Backend::Metal => {
            plan.static_lib("ggml-metal");
        }
        Backend::Rocm => {
            plan.static_lib("ggml-hip");
        }
    }
}

fn add_metal_frameworks(plan: &mut LinkPlan, backend: Backend, target: &Target) {
    if backend == Backend::Metal && (target.os == Os::MacOs || target.os == Os::Ios) {
        plan.framework("Metal")
            .framework("MetalKit")
            .framework("MetalPerformanceShaders");
    }
}

fn locate_cuda_lib_dir(target: &Target) -> Option<PathBuf> {
    let home = vars::get(vars::CUDA_PATH).or_else(|| vars::get(vars::CUDA_HOME))?;
    let path = PathBuf::from(home);
    let lib_subdir = if target.os == Os::Windows {
        "lib/x64"
    } else {
        "lib64"
    };
    let candidate = path.join(lib_subdir);
    candidate.is_dir().then_some(candidate)
}

fn locate_source_dir() -> Result<PathBuf, String> {
    if let Some(custom) = vars::get(vars::SOURCE_DIR) {
        return Ok(PathBuf::from(custom));
    }
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|_| "CARGO_MANIFEST_DIR is not set".to_owned())?;
    let candidate = PathBuf::from(manifest_dir).join(SUBMODULE_RELATIVE);
    if !candidate.join(LLAMA_HEADER).exists() {
        return Err(format!(
            "llama.cpp submodule is missing at `{}`. Run `git submodule update --init --recursive` or set `{}`.",
            candidate.display(),
            vars::SOURCE_DIR,
        ));
    }
    Ok(candidate)
}
