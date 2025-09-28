/** @type {import('tailwindcss').Config} */
export default {
	content: ['./src/**/*.{html,js,svelte,ts}'],
	theme: {
		extend: {
			colors: {
				// Bloomberg Terminal Color Palette
				'terminal': {
					'black': '#000000',
					'dark': '#1a1a1a',
					'panel': '#2d2d2d',
					'border': '#404040'
				},
				'bloomberg': {
					'orange': '#FF6600',
					'blue': '#0066CC',
					'amber': '#FFBF00',
					'green': '#00FF00',
					'red': '#FF0000',
					'white': '#FFFFFF',
					'gray': '#CCCCCC',
					'dark-gray': '#666666'
				},
				// Keep some gray variants for compatibility
				gray: {
					900: '#000000', // Now maps to terminal black
					800: '#1a1a1a', // Now maps to terminal dark
					700: '#2d2d2d', // Now maps to terminal panel
					600: '#404040', // Now maps to terminal border
					400: '#CCCCCC', // Now maps to bloomberg gray
					300: '#FFFFFF'  // Now maps to bloomberg white
				}
			},
			fontFamily: {
				'terminal': ['Consolas', 'Monaco', 'Courier New', 'monospace'],
				'mono': ['Consolas', 'Monaco', 'Courier New', 'monospace']
			},
			fontSize: {
				'terminal': ['14px', '1.2'],
				'terminal-sm': ['12px', '1.1'],
				'terminal-lg': ['16px', '1.3']
			},
			spacing: {
				'terminal': '2px'
			}
		}
	},
	plugins: []
};