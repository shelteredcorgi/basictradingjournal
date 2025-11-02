<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { createEventDispatcher } from 'svelte';
	import StrategyManager from '$lib/components/StrategyManager.svelte';
	import MistakeManager from '$lib/components/MistakeManager.svelte';
	import CSVImporter from '$lib/components/CSVImporter.svelte';
	import FeeTemplateManager from '$lib/components/FeeTemplateManager.svelte';
	import HyperliquidWallet from '$lib/components/HyperliquidWallet.svelte';

	const dispatch = createEventDispatcher();

	export let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';

	let isOpen = false;
	let dropdownElement: HTMLDivElement;

	// Modal states
	let showStrategyManager = false;
	let showMistakeManager = false;
	let showCSVImporter = false;
	let showFeeTemplateManager = false;
	let showHyperliquidWallet = false;

	function toggleDropdown() {
		isOpen = !isOpen;
	}

	function closeDropdown() {
		isOpen = false;
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			closeDropdown();
		}
	}

	function handleClickOutside(event: MouseEvent) {
		if (dropdownElement && !dropdownElement.contains(event.target as Node)) {
			closeDropdown();
		}
	}

	// Export functionality
	async function exportToCSV() {
		try {
			const filter = marketTypeFilter === 'all' ? null : marketTypeFilter;
			const csvContent = await invoke<string>('export_trades_csv', {
				marketTypeFilter: filter
			});

			// Create and download the CSV file
			const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
			const link = document.createElement('a');
			if (link.download !== undefined) {
				const url = URL.createObjectURL(blob);
				link.setAttribute('href', url);
				link.setAttribute('download', `trading_journal_${marketTypeFilter}_${new Date().toISOString().split('T')[0]}.csv`);
				link.style.visibility = 'hidden';
				document.body.appendChild(link);
				link.click();
				document.body.removeChild(link);
			}
			closeDropdown();
		} catch (error) {
			console.error('Failed to export CSV:', error);
			alert('Failed to export CSV: ' + error);
		}
	}

	function generateReport() {
		alert('Generate Report functionality coming soon!');
		closeDropdown();
	}

	// Settings actions
	function openStrategyManager() {
		showStrategyManager = true;
		closeDropdown();
	}

	function openMistakeManager() {
		showMistakeManager = true;
		closeDropdown();
	}

	function openCSVImporter() {
		showCSVImporter = true;
		closeDropdown();
	}

	function openFeeTemplateManager() {
		showFeeTemplateManager = true;
		closeDropdown();
	}

	function openHyperliquidWallet() {
		showHyperliquidWallet = true;
		closeDropdown();
	}

	// Handle import completion
	function handleImportComplete() {
		dispatch('importComplete');
	}
</script>

<svelte:window on:click={handleClickOutside} on:keydown={handleKeydown} />

<div class="relative" bind:this={dropdownElement}>
	<!-- Settings Button -->
	<button
		on:click={toggleDropdown}
		class="bg-gray-600 hover:bg-gray-700 px-4 py-2 rounded font-medium transition-colors flex items-center gap-2 {isOpen ? 'bg-gray-700' : ''}"
		aria-haspopup="true"
		aria-expanded={isOpen}
	>
		⚙️ Settings
		<svg
			class="w-4 h-4 transition-transform {isOpen ? 'rotate-180' : ''}"
			fill="none"
			stroke="currentColor"
			viewBox="0 0 24 24"
		>
			<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7"></path>
		</svg>
	</button>

	<!-- Dropdown Menu -->
	{#if isOpen}
		<div
			class="absolute right-0 mt-2 w-64 bg-gray-800 rounded-lg shadow-xl border border-gray-700 z-50"
			role="menu"
			aria-orientation="vertical"
		>
			<div class="py-2">
				<!-- Settings Section -->
				<div class="px-4 py-2 text-xs font-semibold text-gray-400 uppercase tracking-wider">
					Configuration
				</div>

				<button
					on:click={openStrategyManager}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-blue-400">📋</span>
					<div>
						<div class="font-medium">Strategy Templates</div>
						<div class="text-xs text-gray-400">Manage trading strategies</div>
					</div>
				</button>

				<button
					on:click={openMistakeManager}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-red-400">⚠️</span>
					<div>
						<div class="font-medium">Mistake Taxonomy</div>
						<div class="text-xs text-gray-400">Track trading mistakes</div>
					</div>
				</button>

				<button
					on:click={openFeeTemplateManager}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-green-400">💰</span>
					<div>
						<div class="font-medium">Fee Templates</div>
						<div class="text-xs text-gray-400">Commission structures</div>
					</div>
				</button>

				<button
					on:click={openCSVImporter}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-purple-400">📥</span>
					<div>
						<div class="font-medium">Data Import</div>
						<div class="text-xs text-gray-400">Import from CSV files</div>
					</div>
				</button>

				<button
					on:click={openHyperliquidWallet}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-cyan-400">🔗</span>
					<div>
						<div class="font-medium">Hyperliquid Wallets</div>
						<div class="text-xs text-gray-400">Track on-chain positions</div>
					</div>
				</button>

				<!-- Divider -->
				<div class="border-t border-gray-700 my-2"></div>

				<!-- Export Section -->
				<div class="px-4 py-2 text-xs font-semibold text-gray-400 uppercase tracking-wider">
					Export & Reports
				</div>

				<button
					on:click={exportToCSV}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-blue-400">📊</span>
					<div>
						<div class="font-medium">Export to CSV</div>
						<div class="text-xs text-gray-400">Download trade data</div>
					</div>
				</button>

				<button
					on:click={generateReport}
					class="w-full text-left px-4 py-2 text-sm text-white hover:bg-gray-700 flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-yellow-400">📄</span>
					<div>
						<div class="font-medium">Generate Report</div>
						<div class="text-xs text-gray-400">Coming soon</div>
					</div>
				</button>
			</div>
		</div>
	{/if}
</div>

<!-- Modals -->
<StrategyManager bind:isOpen={showStrategyManager} />
<MistakeManager bind:isOpen={showMistakeManager} />
<CSVImporter
	bind:isOpen={showCSVImporter}
	on:importComplete={handleImportComplete}
/>
<FeeTemplateManager bind:isOpen={showFeeTemplateManager} />
<HyperliquidWallet bind:isOpen={showHyperliquidWallet} />