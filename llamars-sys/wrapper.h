/* SPDX-License-Identifier: MIT OR Apache-2.0 */
/*
 * `llamars-sys` bindgen entry point.
 *
 * Includes every public C header that the upstream `llama.cpp` project
 * exports. The Rust-facing `llamars` layer re-exports the relevant subset of
 * these symbols through safe wrappers; downstream consumers should not need
 * to look at this file directly.
 *
 * Headers are listed roughly bottom-up (lowest-level first) so that bindgen's
 * type-resolution remains deterministic across platforms.
 */
#ifndef LLAMARS_SYS_WRAPPER_H
#define LLAMARS_SYS_WRAPPER_H

#include "ggml.h"
#include "ggml-alloc.h"
#include "ggml-backend.h"
#include "ggml-cpu.h"
#include "ggml-opt.h"
#include "gguf.h"

#include "llama.h"

#endif /* LLAMARS_SYS_WRAPPER_H */
