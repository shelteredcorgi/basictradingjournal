/** @type {import('tailwindcss').Config} */
export default {
	content: ['./src/**/*.{html,js,svelte,ts}'],
	theme: {
		extend: {
			colors: {
				// Standardized color palette (max 5 colors)
				'terminal': {
					'black': '#000000',      // Background
					'dark': '#1a1a1a',       // Panels/Cards
					'border': '#404040',     // Borders
					'text': '#FFFFFF',       // Primary text
					'muted': '#CCCCCC'       // Secondary text
				},
				'primary': '#FF6600',        // Orange - Main accent
				'success': '#00FF00',        // Green - Wins/Positive
				'warning': '#FFBF00',        // Amber - Warnings/Neutral
				'danger': '#FF0000',         // Red - Losses/Errors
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