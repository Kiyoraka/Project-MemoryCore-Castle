# Castle engine

A local model run by MemoryCore Castle itself: llama.cpp (a submodule at a pinned commit) through a thin layer of our own Rust. Castle downloads it from its own release when a member presses **Download** in HOME > BRAIN; nobody needs it to build Castle.

```
git submodule update --init --depth 1
node scripts/castle-engine.mjs cuda --card --test    # NVIDIA, this computer's card only: the quick way to try it
node scripts/castle-engine.mjs vulkan --test         # any card; needs the Vulkan SDK
```

It listens on 127.0.0.1 and answers only an ask that carries the key it was started with (`CASTLE_ENGINE_KEY`). A `castle-engine-v*` tag publishes both builds (`.github/workflows/castle-engine.yml`); their sizes and SHA-256 are then pinned in `src-tauri/src/engine_host.rs`.

Licences: this crate and llama.cpp are MIT; `vendor/llama-cpp-sys-2` is MIT or Apache-2.0. The CUDA build carries three files NVIDIA names as redistributable (cudart, cublas, cublasLt) with NVIDIA's licence beside them.
