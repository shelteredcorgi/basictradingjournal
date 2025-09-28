<script lang="ts">
	import { formatShortcut, type ShortcutHandler } from '$lib/utils/shortcuts';

	export let isOpen = false;
	export let shortcuts: ShortcutHandler[] = [];

	const features = [
		{
			category: 'Trade Management',
			items: [
				{ name: 'Quick Add Trade', description: 'Add a new trade with keyboard-first interface' },
				{ name: 'Trade Details', description: 'View comprehensive trade information with MAE/MFE tracking' },
				{ name: 'Trade Legs', description: 'Track multiple entries and exits for complex positions' },
				{ name: 'P&L Calculation', description: 'Automatic profit/loss calculation with fee tracking' }
			]
		},
		{
			category: 'Analytics & Reporting',
			items: [
				{ name: 'Performance Metrics', description: 'Win rate, expectancy, Sharpe ratio, and more' },
				{ name: 'Interactive Charts', description: 'Equity curves and R-multiple distribution' },
				{ name: 'Prediction Market Analytics', description: 'Brier scores and calibration tracking' },
				{ name: 'CSV Export', description: 'Export filtered data for external analysis' }
			]
		},
		{
			category: 'Advanced Features',
			items: [
				{ name: 'Strategy Templates', description: 'Create reusable trading strategy configurations' },
				{ name: 'Mistake Taxonomy', description: 'Track and categorize trading errors for learning' },
				{ name: 'CSV Import', description: 'Import trades from broker CSV files with smart mapping' },
				{ name: 'Fee Templates', description: 'Automatic commission calculation for different brokers' }
			]
		},
		{
			category: 'Market Support',
			items: [
				{ name: 'Traditional Markets', description: 'Stocks, options, forex, and futures trading' },
				{ name: 'Prediction Markets', description: 'Full support for Polymarket, Kalshi, and similar platforms' },
				{ name: 'Cryptocurrency', description: 'Track crypto trades with exchange-specific features' },
				{ name: 'Multi-Asset', description: 'Unified tracking across all asset classes' }
			]
		}
	];

	function close() {
		isOpen = false;
	}
</script>

{#if isOpen}
	<div class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4">
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<div>
					<h2 class="text-xl font-semibold text-white">Help & Shortcuts</h2>
					<p class="text-gray-400 text-sm mt-1">Basic Trading Journal User Guide</p>
				</div>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close Help Modal"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<!-- Content -->
			<div class="p-6 overflow-y-auto max-h-[70vh]">
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-8">
					<!-- Keyboard Shortcuts -->
					<div>
						<h3 class="text-lg font-medium text-white mb-4 flex items-center gap-2">
							⌨️ Keyboard Shortcuts
						</h3>
						{#if shortcuts.length > 0}
							<div class="space-y-2">
								{#each shortcuts as shortcut}
									<div class="flex justify-between items-center p-2 bg-gray-700 rounded">
										<span class="text-gray-300">{shortcut.description}</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs font-mono">
											{formatShortcut(shortcut)}
										</kbd>
									</div>
								{/each}
							</div>
						{:else}
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-2">Global Shortcuts</h4>
								<div class="space-y-2 text-sm">
									<div class="flex justify-between">
										<span class="text-gray-300">Quick Add Trade</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">Cmd+N</kbd>
									</div>
									<div class="flex justify-between">
										<span class="text-gray-300">Search & Filter</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">Cmd+K</kbd>
									</div>
									<div class="flex justify-between">
										<span class="text-gray-300">Analytics</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">Cmd+A</kbd>
									</div>
									<div class="flex justify-between">
										<span class="text-gray-300">Settings</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">Cmd+,</kbd>
									</div>
									<div class="flex justify-between">
										<span class="text-gray-300">Help</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">?</kbd>
									</div>
									<div class="flex justify-between">
										<span class="text-gray-300">Close Modal</span>
										<kbd class="px-2 py-1 bg-gray-600 rounded text-xs">Esc</kbd>
									</div>
								</div>
							</div>
						{/if}
					</div>

					<!-- Quick Start Guide -->
					<div>
						<h3 class="text-lg font-medium text-white mb-4 flex items-center gap-2">
							🚀 Quick Start
						</h3>
						<div class="space-y-4">
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-2">1. Add Your First Trade</h4>
								<p class="text-gray-300 text-sm">
									Press <kbd class="px-1 bg-gray-600 rounded text-xs">Cmd+N</kbd> or click "Quick Add" to log a trade.
									Choose between traditional markets or prediction markets.
								</p>
							</div>
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-2">2. View Analytics</h4>
								<p class="text-gray-300 text-sm">
									Visit the Analytics page to see your performance metrics, charts, and export data.
								</p>
							</div>
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-2">3. Configure Tools</h4>
								<p class="text-gray-300 text-sm">
									Go to Settings to set up strategy templates, mistake categories, and import tools.
								</p>
							</div>
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-2">4. Track Details</h4>
								<p class="text-gray-300 text-sm">
									Click "View Details" on any trade to add MAE/MFE metrics and track mistakes.
								</p>
							</div>
						</div>
					</div>
				</div>

				<!-- Features Overview -->
				<div class="mt-8">
					<h3 class="text-lg font-medium text-white mb-4">📋 Features Overview</h3>
					<div class="grid grid-cols-1 md:grid-cols-2 gap-6">
						{#each features as section}
							<div class="bg-gray-700 p-4 rounded-lg">
								<h4 class="text-white font-medium mb-3">{section.category}</h4>
								<div class="space-y-2">
									{#each section.items as item}
										<div>
											<div class="text-blue-400 text-sm font-medium">{item.name}</div>
											<div class="text-gray-300 text-xs">{item.description}</div>
										</div>
									{/each}
								</div>
							</div>
						{/each}
					</div>
				</div>

				<!-- Support Info -->
				<div class="mt-8 p-4 bg-blue-900 bg-opacity-30 rounded-lg">
					<h4 class="text-blue-400 font-medium mb-2">💡 Tips & Best Practices</h4>
					<div class="text-sm text-gray-300 space-y-1">
						<div>• Use strategy templates to maintain consistent position sizing and risk management</div>
						<div>• Track mistakes immediately after trades to build better discipline</div>
						<div>• Review MAE/MFE metrics to improve entry and exit timing</div>
						<div>• Export data regularly for external analysis and backup</div>
						<div>• Use prediction market features to track forecasting accuracy</div>
					</div>
				</div>

				<!-- Version Info -->
				<div class="mt-6 text-center text-xs text-gray-500">
					<p>Basic Trading Journal v1.0 • Local-first • Privacy-focused</p>
					<p>Built with Tauri + SvelteKit • All data stored locally on your device</p>
				</div>
			</div>
		</div>
	</div>
{/if}