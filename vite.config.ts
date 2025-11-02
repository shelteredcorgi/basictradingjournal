import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [sveltekit()],
	clearScreen: false,
	server: {
		port: 5173,
		strictPort: true,
		watch: {
			ignored: ["**/src-tauri/**"]
		}
	},
	build: {
		rollupOptions: {
			output: {
				manualChunks: {
					// Separate Chart.js into its own chunk (it's heavy)
					'chartjs': ['chart.js'],
					// Separate vendor code
					'vendor': ['@tauri-apps/api']
				}
			}
		},
		chunkSizeWarningLimit: 1000,
		// Enable tree-shaking and minification
		minify: 'terser',
		terserOptions: {
			compress: {
				drop_console: false, // Keep console in dev, remove in production if needed
				passes: 2
			}
		}
	},
	optimizeDeps: {
		include: ['chart.js', '@tauri-apps/api'],
		exclude: ['chartjs-adapter-date-fns'] // Exclude if not needed initially
	}
});