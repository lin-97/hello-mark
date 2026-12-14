import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { fileURLToPath } from 'node:url'

export default defineConfig(({ mode }) => ({
  plugins: [react()],
  // ArkWeb intercepts document requests. Keep the worker independent of that URL handler.
  resolve: {
    alias:
      mode === 'harmony'
        ? {
            './analysis.worker?worker':
              fileURLToPath(new URL('./src/analysis.worker.ts', import.meta.url)) + '?worker&inline',
          }
        : {},
  },
  optimizeDeps: { entries: ['index.html'] },
  server: { host: '127.0.0.1', port: 1420, strictPort: true },
  clearScreen: false,
}))
