// Builds Castle's own engine (castle-engine/), for a developer's computer and for its own release
// (.github/workflows/castle-engine.yml).
//   node scripts/castle-engine.mjs vulkan [--test]   any graphics card: the Vulkan SDK (VULKAN_SDK), LLVM, CMake
//   node scripts/castle-engine.mjs cuda [--test]     NVIDIA: the CUDA toolkit (CUDA_PATH), LLVM, CMake
//   ... --card                                       (cuda) only this computer's own generation of card: much quicker
// llama.cpp is a submodule: `git submodule update --init --depth 1` first.
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const crate = join(dirname(fileURLToPath(import.meta.url)), '..', 'castle-engine')
const [build, ...flags] = process.argv.slice(2)
if (!['vulkan', 'cuda'].includes(build)) throw new Error('Say which build: vulkan or cuda.')
if (!existsSync(join(crate, 'vendor', 'llama-cpp-sys-2', 'llama.cpp', 'CMakeLists.txt'))) throw new Error('llama.cpp is not here: git submodule update --init --depth 1')

// the cards a CUDA build serves: Turing (GTX 16, RTX 20) to Blackwell (RTX 50); older ones take the Vulkan build
const CARDS = '75;80;86;89;90;120'
const usual = 'C:\\Program Files\\NVIDIA GPU Computing Toolkit\\CUDA'
function toolkit() {
  if (process.env.CUDA_PATH && existsSync(process.env.CUDA_PATH)) return process.env.CUDA_PATH
  const newest = existsSync(usual) ? readdirSync(usual).filter((v) => /^v\d/.test(v)).sort((a, b) => a.localeCompare(b, undefined, { numeric: true })).pop() : null
  if (!newest) throw new Error('The CUDA build needs the CUDA toolkit (CUDA_PATH is not set).')
  return join(usual, newest)
}
/** The generation of this computer's own card, as CUDA counts it ("8.9" -> "89"). */
function ownCard() {
  return execFileSync('nvidia-smi', ['--query-gpu=compute_cap', '--format=csv,noheader'], { encoding: 'utf8' }).split(/\r?\n/)[0].trim().replace('.', '')
}

const env = { ...process.env, LIBCLANG_PATH: process.env.LIBCLANG_PATH ?? 'C:\\Program Files\\LLVM\\bin' }
const extra = ['C:\\Program Files\\CMake\\bin', env.LIBCLANG_PATH]
if (build === 'cuda') {
  const cuda = toolkit()
  Object.assign(env, { CUDA_PATH: cuda, CudaToolkitDir: cuda.endsWith('\\') ? cuda : `${cuda}\\`, CMAKE_CUDA_ARCHITECTURES: flags.includes('--card') ? ownCard() : CARDS })
  extra.push(join(cuda, 'bin'), join(cuda, 'bin', 'x64'))
} else if (!process.env.VULKAN_SDK) {
  throw new Error('The Vulkan build needs the Vulkan SDK (VULKAN_SDK is not set).')
}
env.PATH = [...extra.filter((p) => existsSync(p)), process.env.PATH].join(';')

// each build in a folder of its own, and a short one: under a long path Microsoft's compiler cannot write its files
const target = join(process.env.CASTLE_ENGINE_TARGET ?? join(process.env.LOCALAPPDATA, 'castle-engine-build'), build)
for (const verb of flags.includes('--test') ? ['test', 'build'] : ['build']) {
  execFileSync('cargo', [verb, '--release', '--locked', '--features', build, '--target-dir', target, '--manifest-path', join(crate, 'Cargo.toml')], { stdio: 'inherit', env })
}
console.log(`castle-engine (${build}): ${join(target, 'release', 'castle-engine.exe')}`)
