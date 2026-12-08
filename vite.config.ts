import { defineConfig, type Plugin } from 'vite'

const MUYA_ES_DIR_RE = /[\\/]@muyajs[\\/]core[\\/]lib[\\/]es[\\/]/
const MUYA_MERMAID_IMPORT_RE = /^\.\.\/mermaid\.core-[^/]+\.mjs$/

function fixMuyaMermaid(): Plugin {
  return {
    name: 'fix-muya-mermaid',
    enforce: 'pre',
    resolveId(source, importer) {
      if (importer && MUYA_ES_DIR_RE.test(importer) && MUYA_MERMAID_IMPORT_RE.test(source)) {
        return this.resolve('mermaid', importer, { skipSelf: true })
      }
      return null
    },
  }
}

export default defineConfig({
  plugins: [fixMuyaMermaid()],
  optimizeDeps: {
    esbuildOptions: {
      plugins: [
        {
          name: 'fix-muya-mermaid-esbuild',
          setup(build) {
            build.onResolve({ filter: MUYA_MERMAID_IMPORT_RE }, (args) => {
              if (MUYA_ES_DIR_RE.test(args.importer)) {
                return build.resolve('mermaid', {
                  resolveDir: args.resolveDir,
                  kind: args.kind,
                })
              }
              return null
            })
          },
        },
      ],
    },
  },
  server: {
    port: 5173,
    fs: {
      allow: ['.', '../marktext'],
    },
  },
})
