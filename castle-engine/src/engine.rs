//! Our own thin layer over llama.cpp's C functions (Phase 94): the few the engine needs - load, read, write, the
//! sampler, and what was read saved to and loaded from the SSD. The `llama-cpp-2` crate lagged behind llama.cpp
//! (it could not load a Qwen4), so the engine speaks to llama.cpp itself and moves with it.
//!
//! Every pointer here is owned by one struct and freed in its Drop; nothing is shared across threads.

use llama_cpp_sys_2 as sys;
use std::ffi::{c_char, CStr, CString};
use std::path::Path;

pub type Token = sys::llama_token;

/// llama.cpp's backend, started once for the process.
pub fn init() {
    unsafe { sys::llama_backend_init() };
}

/// The split parts of a model, in order: `name-00001-of-00003.gguf` gives its siblings; any other file is itself.
pub fn parts(first: &Path) -> Vec<std::path::PathBuf> {
    let name = first.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let Some(at) = name.find("-00001-of-") else { return vec![first.to_path_buf()] };
    let total: usize = name[at + 10..].trim_end_matches(".gguf").parse().unwrap_or(1);
    (1..=total).map(|i| first.with_file_name(format!("{}-{i:05}-of-{total:05}.gguf", &name[..at]))).collect()
}

pub struct Model {
    ptr: *mut sys::llama_model,
    // the override list and its pattern must outlive the model
    _overrides: Vec<sys::llama_model_tensor_buft_override>,
    _pattern: CString,
}

/// The pattern of the expert tensors kept in RAM (pure): every layer's when `on_card` is 0, else the layers from
/// `on_card` on, so the first `on_card` layers keep their experts on the card (llama.cpp's `--n-cpu-moe`, reversed).
pub fn experts_in_ram_pattern(on_card: u32) -> String {
    if on_card == 0 {
        return "\\.ffn_(up|down|gate)_(ch|)exps".into();
    }
    let layers: Vec<String> = (on_card..512).map(|i| i.to_string()).collect();
    format!("^blk\\.({})\\.ffn_(up|down|gate)_(ch|)exps", layers.join("|"))
}

impl Model {
    /// Loads a model (all its split parts). `gpu_layers` layers go on the card; with `experts_in_ram` a
    /// mixture-of-experts model keeps its experts in RAM (a 35B-A3B on a 6 GB card).
    pub fn load(first: &Path, gpu_layers: i32, experts_in_ram: bool) -> Result<Model, String> {
        Self::load_split(first, gpu_layers, experts_in_ram, 0)
    }

    /// As `load`, with the experts of the first `experts_on_card` layers kept on the card (Task 94.4b).
    pub fn load_split(first: &Path, gpu_layers: i32, experts_in_ram: bool, experts_on_card: u32) -> Result<Model, String> {
        let paths: Vec<CString> = parts(first).iter().map(|p| CString::new(p.display().to_string()).map_err(|e| e.to_string())).collect::<Result<_, _>>()?;
        for p in parts(first) {
            if !p.is_file() {
                return Err(format!("{} is not there", p.display()));
            }
        }
        let pattern = CString::new(experts_in_ram_pattern(experts_on_card)).map_err(|e| e.to_string())?;
        let mut overrides = Vec::new();
        let mut params = unsafe { sys::llama_model_default_params() };
        params.n_gpu_layers = gpu_layers;
        if experts_in_ram {
            overrides.push(sys::llama_model_tensor_buft_override { pattern: pattern.as_ptr(), buft: unsafe { sys::ggml_backend_cpu_buffer_type() } });
            overrides.push(sys::llama_model_tensor_buft_override { pattern: std::ptr::null(), buft: std::ptr::null_mut() });
            params.tensor_buft_overrides = overrides.as_ptr();
        }
        let mut ptrs: Vec<*const c_char> = paths.iter().map(|p| p.as_ptr()).collect();
        let ptr = unsafe { sys::llama_model_load_from_splits(ptrs.as_mut_ptr(), ptrs.len(), params) };
        if ptr.is_null() {
            return Err("llama.cpp could not load the model (its log above says why)".into());
        }
        Ok(Model { ptr, _overrides: overrides, _pattern: pattern })
    }

    /// A value of the model's own metadata (`general.architecture`, `qwen4exp.block_count`, ...).
    pub fn meta(&self, key: &str) -> Option<String> {
        let k = CString::new(key).ok()?;
        let mut buf = vec![0 as c_char; 4096];
        let n = unsafe { sys::llama_model_meta_val_str(self.ptr, k.as_ptr(), buf.as_mut_ptr(), buf.len()) };
        if n < 0 {
            return None;
        }
        let bytes: Vec<u8> = buf[..(n as usize).min(buf.len())].iter().map(|c| *c as u8).collect();
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// What one token of the window costs in memory, in bytes (f16 keys and values), from the model's own numbers.
    pub fn kv_bytes_per_token(&self) -> u64 {
        let arch = self.meta("general.architecture").unwrap_or_default();
        let layers = unsafe { sys::llama_model_n_layer(self.ptr) }.max(0) as u64;
        let num = |k: &str| self.meta(&format!("{arch}.{k}")).and_then(|v| v.trim().parse::<u64>().ok());
        // a hybrid model holds a window only in its full-attention layers (every `full_attention_interval`-th of
        // the main layers; the multi-token prediction layers at the end hold none): Qwen4 35B has 10 of 41
        // block_count counts the MTP layers too (llama.cpp's own layer count already leaves them out)
        let main = num("block_count").unwrap_or(layers).saturating_sub(num("nextn_predict_layers").unwrap_or(0));
        let window_layers = window_layers(main, num("full_attention_interval").unwrap_or(0));
        let heads = self.meta(&format!("{arch}.attention.head_count_kv")).map(|v| kv_heads_total(&v, window_layers)).unwrap_or(window_layers);
        let head_dim = num("embedding_length").zip(num("attention.head_count")).map(|(e, h)| e / h.max(1)).unwrap_or(128);
        let key = num("attention.key_length").unwrap_or(head_dim);
        let value = num("attention.value_length").unwrap_or(head_dim);
        heads * (key + value) * 2
    }

    pub fn trained_window(&self) -> i32 {
        unsafe { sys::llama_model_n_ctx_train(self.ptr) }
    }

    fn vocab(&self) -> *const sys::llama_vocab {
        unsafe { sys::llama_model_get_vocab(self.ptr) }
    }

    /// The turn written with the model's own chat template, ending open for the answer; ChatML when it has none.
    pub fn prompt(&self, messages: &[(String, String)]) -> String {
        self.prompt_with(messages, true)
    }

    /// The talk as the model's template writes it; `open` adds the reply's opener at the end (the generation prompt),
    /// without it the talk ends at the last message (where a state is saved for the next turn, Phase 98).
    pub fn prompt_with(&self, messages: &[(String, String)], open: bool) -> String {
        let owned: Vec<(CString, CString)> = messages
            .iter()
            .filter_map(|(r, c)| Some((CString::new(r.as_str()).ok()?, CString::new(c.as_str()).ok()?)))
            .collect();
        let chat: Vec<sys::llama_chat_message> = owned.iter().map(|(r, c)| sys::llama_chat_message { role: r.as_ptr(), content: c.as_ptr() }).collect();
        let tmpl = unsafe { sys::llama_model_chat_template(self.ptr, std::ptr::null()) };
        if !tmpl.is_null() {
            let mut buf = vec![0 as c_char; messages.iter().map(|(r, c)| r.len() + c.len()).sum::<usize>() * 2 + 4096];
            let mut n = unsafe { sys::llama_chat_apply_template(tmpl, chat.as_ptr(), chat.len(), open, buf.as_mut_ptr(), buf.len() as i32) };
            if n as usize > buf.len() {
                buf.resize(n as usize + 1, 0);
                n = unsafe { sys::llama_chat_apply_template(tmpl, chat.as_ptr(), chat.len(), open, buf.as_mut_ptr(), buf.len() as i32) };
            }
            if n > 0 {
                let bytes: Vec<u8> = buf[..n as usize].iter().map(|c| *c as u8).collect();
                return String::from_utf8_lossy(&bytes).into_owned();
            }
        }
        let mut p = String::new();
        for (r, c) in messages {
            p.push_str(&format!("<|im_start|>{r}\n{c}<|im_end|>\n"));
        }
        if open {
            p.push_str("<|im_start|>assistant\n");
        }
        p
    }

    /// The text as tokens, special markers of the template read as such.
    pub fn tokenize(&self, text: &str) -> Vec<Token> {
        let bytes = text.as_bytes();
        let mut out = vec![0 as Token; bytes.len() + 16];
        let mut n = unsafe { sys::llama_tokenize(self.vocab(), bytes.as_ptr() as *const c_char, bytes.len() as i32, out.as_mut_ptr(), out.len() as i32, false, true) };
        if n < 0 {
            out.resize((-n) as usize, 0);
            n = unsafe { sys::llama_tokenize(self.vocab(), bytes.as_ptr() as *const c_char, bytes.len() as i32, out.as_mut_ptr(), out.len() as i32, false, true) };
        }
        out.truncate(n.max(0) as usize);
        out
    }

    /// One token's text, its special markers written out (`<think>` / `</think>`), so Castle's reply reader can
    /// drop the thinking; the end-of-turn marker is never written (the answer stops there).
    pub fn piece(&self, token: Token) -> Vec<u8> {
        let mut buf = vec![0 as c_char; 64];
        let mut n = unsafe { sys::llama_token_to_piece(self.vocab(), token, buf.as_mut_ptr(), buf.len() as i32, 0, true) };
        if n < 0 {
            buf.resize((-n) as usize, 0);
            n = unsafe { sys::llama_token_to_piece(self.vocab(), token, buf.as_mut_ptr(), buf.len() as i32, 0, true) };
        }
        buf[..n.max(0) as usize].iter().map(|c| *c as u8).collect()
    }

    /// The token ends the turn.
    pub fn is_end(&self, token: Token) -> bool {
        unsafe { sys::llama_vocab_is_eog(self.vocab(), token) }
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { sys::llama_model_free(self.ptr) };
    }
}

/// A talk's working memory. It must be dropped before its model (a struct holding both lists it first).
pub struct Context {
    ptr: *mut sys::llama_context,
    window: u32,
    /// Its own CPU threadpool, kept awake between words (Task 94.4d): without one, llama.cpp sets its CPU threads up
    /// again for every word, which cost a third of the writing speed.
    pool: *mut sys::ggml_threadpool,
}

impl Context {
    /// A talk's working memory of `window` tokens.
    pub fn new(model: &Model, window: u32) -> Result<Context, String> {
        Self::with_threads(model, window, 0)
    }

    /// As `new`, with `threads` CPU threads for the work left on the CPU (0: llama.cpp's own choice).
    pub fn with_threads(model: &Model, window: u32, threads: i32) -> Result<Context, String> {
        Self::with_options(model, window, threads, true, false)
    }

    /// As `new`; `kv_on_card` false keeps the window's memory in RAM, for a window larger than the card holds;
    /// `half` keeps its keys and values at 8 bits (q8_0) with flash attention on, about half the memory (Task 94.5b).
    pub fn with_options(model: &Model, window: u32, threads: i32, kv_on_card: bool, half: bool) -> Result<Context, String> {
        let mut p = unsafe { sys::llama_context_default_params() };
        let n = if threads > 0 { threads } else { physical_cores() };
        p.n_threads = n;
        p.n_threads_batch = n;
        p.offload_kqv = kv_on_card;
        if half {
            p.type_k = sys::GGML_TYPE_Q8_0;
            p.type_v = sys::GGML_TYPE_Q8_0;
            p.flash_attn_type = sys::LLAMA_FLASH_ATTN_TYPE_ENABLED;
        }
        p.n_ctx = window;
        p.n_batch = BATCH as u32;
        p.n_ubatch = 512;
        let ptr = unsafe { sys::llama_init_from_model(model.ptr, p) };
        if ptr.is_null() {
            return Err(format!("llama.cpp could not make a window of {window} tokens"));
        }
        // one threadpool for reading and writing, as llama.cpp's own tools make it: every physical core, polling
        let pool = unsafe {
            let mut tp = sys::ggml_threadpool_params_default(n);
            tp.poll = 50;
            sys::ggml_threadpool_new(&mut tp)
        };
        if !pool.is_null() {
            unsafe { sys::llama_attach_threadpool(ptr, pool, std::ptr::null_mut()) };
        }
        Ok(Context { ptr, window, pool })
    }

    /// Cuts what was read from `keep` on; false when this model's memory cannot be cut part-way (a recurrent layer).
    pub fn keep_first(&mut self, keep: usize) -> bool {
        unsafe { sys::llama_memory_seq_rm(sys::llama_get_memory(self.ptr), 0, keep as i32, -1) }
    }

    /// Forgets everything read.
    pub fn clear(&mut self) {
        unsafe { sys::llama_memory_clear(sys::llama_get_memory(self.ptr), true) };
    }

    /// Reads `tokens` from position `from`; the logits of the last one are kept for sampling.
    pub fn read(&mut self, tokens: &[Token], from: usize) -> Result<(), String> {
        let mut batch = unsafe { sys::llama_batch_init(BATCH as i32, 0, 1) };
        let result = (|| {
            for (ci, chunk) in tokens.chunks(BATCH).enumerate() {
                batch.n_tokens = chunk.len() as i32;
                for (i, t) in chunk.iter().enumerate() {
                    unsafe {
                        *batch.token.add(i) = *t;
                        *batch.pos.add(i) = (from + ci * BATCH + i) as i32;
                        *batch.n_seq_id.add(i) = 1;
                        *(*batch.seq_id.add(i)) = 0;
                        *batch.logits.add(i) = i8::from(ci * BATCH + i == tokens.len() - 1);
                    }
                }
                let code = unsafe { sys::llama_decode(self.ptr, batch) };
                if code != 0 {
                    return Err(format!("llama.cpp could not read (code {code})"));
                }
            }
            Ok(())
        })();
        unsafe { sys::llama_batch_free(batch) };
        result
    }

    /// Saves what was read (`tokens` are its words) to a file on the SSD.
    pub fn save(&self, path: &Path, tokens: &[Token]) -> Result<(), String> {
        let c = CString::new(path.display().to_string()).map_err(|e| e.to_string())?;
        unsafe { sys::llama_state_save_file(self.ptr, c.as_ptr(), tokens.as_ptr(), tokens.len()) }.then_some(()).ok_or_else(|| "the state could not be saved".into())
    }

    /// Loads what was read from a file; its words come back.
    pub fn load(&mut self, path: &Path) -> Result<Vec<Token>, String> {
        let c = CString::new(path.display().to_string()).map_err(|e| e.to_string())?;
        let mut out = vec![0 as Token; self.window as usize];
        let mut n = 0usize;
        let ok = unsafe { sys::llama_state_load_file(self.ptr, c.as_ptr(), out.as_mut_ptr(), out.len(), &mut n) };
        if !ok {
            return Err("the state could not be loaded (another model or window?)".into());
        }
        out.truncate(n);
        Ok(out)
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            sys::llama_free(self.ptr);
            if !self.pool.is_null() {
                sys::ggml_threadpool_free(self.pool);
            }
        }
    }
}

/// The CPU's physical cores (llama.cpp's own tools use them all on Windows); the logical count halved, at least 4.
pub fn physical_cores() -> i32 {
    #[cfg(windows)]
    {
        let n = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "(Get-CimInstance Win32_Processor | Measure-Object NumberOfCores -Sum).Sum"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<i32>().ok());
        if let Some(n) = n.filter(|n| *n > 0) {
            return n;
        }
    }
    std::thread::available_parallelism().map(|n| (n.get() as i32 / 2).max(4)).unwrap_or(4)
}

/// The key-value heads of all layers (pure): one number for every layer, or a list per layer (a hybrid model
/// gives its recurrent layers 0).
pub fn kv_heads_total(value: &str, layers: u64) -> u64 {
    let v = value.trim();
    if v.starts_with('[') {
        v.trim_matches(['[', ']']).split(',').filter_map(|n| n.trim().parse::<u64>().ok()).sum()
    } else {
        v.parse::<u64>().map(|n| n * layers).unwrap_or(layers)
    }
}

/// The layers that hold a window (pure): every layer, or every `interval`-th one in a hybrid model.
pub fn window_layers(main_layers: u64, interval: u64) -> u64 {
    if interval > 1 { main_layers / interval } else { main_layers }
}

/// What one token of window costs with Half-size memory on (pure): q8_0 keeps 32 values in 34 bytes, against 64.
pub fn kv_bytes(f16_per_token: u64, half: bool) -> u64 {
    if half { f16_per_token * 17 / 32 } else { f16_per_token }
}

/// The PC's free memory in bytes: (the cards' together, RAM).
pub fn free_memory() -> (u64, u64) {
    let (mut card, mut ram) = (0u64, 0u64);
    unsafe {
        for i in 0..sys::ggml_backend_dev_count() {
            let dev = sys::ggml_backend_dev_get(i);
            let (mut free, mut total) = (0usize, 0usize);
            sys::ggml_backend_dev_memory(dev, &mut free, &mut total);
            match sys::ggml_backend_dev_type(dev) {
                sys::GGML_BACKEND_DEVICE_TYPE_GPU => card += free as u64,
                sys::GGML_BACKEND_DEVICE_TYPE_CPU => ram = ram.max(free as u64),
                _ => {}
            }
        }
    }
    (card, ram)
}

/// How many tokens are read in one step.
pub const BATCH: usize = 2048;

/// Picks each next token: top-k 20, top-p 0.95, temperature 0.8 (Qwen's own settings).
pub struct Sampler(*mut sys::llama_sampler);

impl Sampler {
    pub fn new(seed: u32) -> Sampler {
        unsafe {
            let chain = sys::llama_sampler_chain_init(sys::llama_sampler_chain_default_params());
            sys::llama_sampler_chain_add(chain, sys::llama_sampler_init_top_k(20));
            sys::llama_sampler_chain_add(chain, sys::llama_sampler_init_top_p(0.95, 1));
            sys::llama_sampler_chain_add(chain, sys::llama_sampler_init_temp(0.8));
            sys::llama_sampler_chain_add(chain, sys::llama_sampler_init_dist(seed));
            Sampler(chain)
        }
    }

    /// The next token after what the context last read.
    pub fn next(&mut self, ctx: &Context) -> Token {
        unsafe {
            let t = sys::llama_sampler_sample(self.0, ctx.ptr, -1);
            sys::llama_sampler_accept(self.0, t);
            t
        }
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        unsafe { sys::llama_sampler_free(self.0) };
    }
}

/// A C string from llama.cpp, read (None when null).
#[allow(dead_code)]
fn text(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_experts_kept_in_ram_start_after_the_layers_on_the_card() {
        assert_eq!(experts_in_ram_pattern(0), "\\.ffn_(up|down|gate)_(ch|)exps");
        let p = experts_in_ram_pattern(3);
        assert!(p.starts_with("^blk\\.(3|4|5|") && !p.contains("(0|") && !p.contains("|2|"));
    }

    #[test]
    fn a_hybrid_model_holds_its_window_in_its_attention_layers_only() {
        assert_eq!(window_layers(40, 4), 10, "Qwen4 35B: 41 blocks, one MTP layer, every fourth holds a window");
        assert_eq!(window_layers(32, 0), 32);
        assert_eq!(kv_heads_total("2", window_layers(40, 4)) * (256 + 256) * 2, 20_480, "20 KB a token, as llama.cpp's own log says");
    }

    #[test]
    fn half_size_memory_costs_a_little_over_half() {
        assert_eq!(kv_bytes(81_920, false), 81_920);
        assert_eq!(kv_bytes(81_920, true), 43_520);
    }

    #[test]
    fn the_key_value_heads_are_counted_per_layer() {
        assert_eq!(kv_heads_total("2", 41), 82);
        assert_eq!(kv_heads_total("[2, 0, 0, 2]", 4), 4, "a hybrid model's recurrent layers hold no keys");
        assert_eq!(kv_heads_total("?", 10), 10);
    }

    #[test]
    fn a_split_model_names_its_parts() {
        let p = parts(Path::new("D:/m/qwen4-35b-a3b-00001-of-00002.gguf"));
        assert_eq!(p, vec![Path::new("D:/m/qwen4-35b-a3b-00001-of-00002.gguf").to_path_buf(), Path::new("D:/m/qwen4-35b-a3b-00002-of-00002.gguf").to_path_buf()]);
        assert_eq!(parts(Path::new("D:/m/sha256-abc")), vec![Path::new("D:/m/sha256-abc").to_path_buf()]);
    }
}
