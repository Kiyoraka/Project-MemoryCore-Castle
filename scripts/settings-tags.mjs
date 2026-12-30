// Settings' search knows every setting by the words of its own pages. This reads those words while Castle is built, so
// the pages' source text is never shipped inside it (a page of source in one string also looks like malware to an
// antivirus: on Dec 30 2026 Windows blocked a build over it). `import tags from './Pane.vue?settings-tags'`.
import { readFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { tagsOf } from '../src/components/settings/settingsearch.js'

const ASKED = '?settings-tags'
const OURS = '\0settings-tags:'

export function settingsTags() {
  let root = process.cwd()
  return {
    name: 'settings-tags',
    enforce: 'pre',
    configResolved(config) {
      root = config.root
    },
    resolveId(source, importer) {
      if (!source.endsWith(ASKED)) return null
      const path = source.slice(0, -ASKED.length)
      // the name must not end in .vue, or the Vue plugin would take it for a component
      return `${OURS}${path.startsWith('/') ? resolve(root, `.${path}`) : resolve(dirname(importer ?? root), path)}.js`
    },
    load(id) {
      if (!id.startsWith(OURS)) return null
      const file = id.slice(OURS.length, -3)
      this.addWatchFile(file)
      return `export default ${JSON.stringify(tagsOf(readFileSync(file, 'utf8')))}`
    },
  }
}
