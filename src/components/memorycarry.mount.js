// For the panel test: the tests run without a DOM and Vite compiles their .vue imports for a server
// render, so this compiles a component and its .vue children for the page.
import * as vue from 'vue'
import { compileScript, parse } from 'vue/compiler-sfc'
import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'

export async function pageComponent(file) {
  const { descriptor } = parse(readFileSync(file, 'utf8'))
  let code = compileScript(descriptor, { id: 'test', inlineTemplate: true }).content
  const modules = []
  for (const [line, names, from] of [...code.matchAll(/^import\s+([^'"]+?)\s+from\s+['"]([^'"]+)['"];?$/gm)]) {
    const path = from.startsWith('.') ? resolve(dirname(file), from) : null
    const loaded = from === 'vue' ? vue : path.endsWith('.vue') ? { default: await pageComponent(path) } : await import(/* @vite-ignore */ path)
    const at = `modules[${modules.push(loaded) - 1}]`
    code = code.replace(line, () => (names.startsWith('{') ? `const ${names.replace(/\s+as\s+/g, ': ')} = ${at}` : `const ${names} = ${at}.default`))
  }
  return new Function('modules', code.replace('export default', 'return'))(modules)
}
