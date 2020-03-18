krusty
======

Kotlin-Rust FFI without the pain (2020).

The problem: JNI is manual, string marshalling is
error-prone, and every project reinvented it badly.
Krusty generates the glue from Rust types:

* `gen/`  — the codegen (Rust -> C header -> Kotlin)
* `core/` — a small Rust core used in the examples
* `kotlin/` — generated + hand-written Kotlin wrapper

Status: 2020-2022, used in our mobile app for image
processing. v1.0.0 = stable string/buffer/vec
marshalling.
