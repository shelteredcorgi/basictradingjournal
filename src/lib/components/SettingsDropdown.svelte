<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { createEventDispatcher } from 'svelte';
	import StrategyManager from '$lib/components/StrategyManager.svelte';
	import MistakeManager from '$lib/components/MistakeManager.svelte';
	import CSVImporter from '$lib/components/CSVImporter.svelte';
	import FeeTemplateManager from '$lib/components/FeeTemplateManager.svelte';
	import HyperliquidWallet from '$lib/components/HyperliquidWallet.svelte';
	import PreferencesModal from '$lib/components/PreferencesModal.svelte';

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
	let showPreferences = false;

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

	async function backupDatabase() {
		try {
			const result = await invoke<string>('backup_database');
			alert(result);
			closeDropdown();
		} catch (error) {
			console.error('Failed to backup database:', error);
			alert('Failed to backup database: ' + error);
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

	function openPreferences() {
		showPreferences = true;
		closeDropdown();
	}

	// Handle import completion
	function handleImportComplete() {
		dispatch('importComplete');
	}

	function handlePreferencesUpdated(event: CustomEvent) {
		dispatch('preferencesUpdated', event.detail);
	}
</script>

<svelte:window on:click={handleClickOutside} on:keydown={handleKeydown} />

<div class="relative" bind:this={dropdownElement}>
	<!-- Settings Button -->
	<button
		on:click={toggleDropdown}
		class="bg-terminal-dark terminal-border px-4 py-2 text-terminal-text hover:border-primary font-terminal transition-colors flex items-center gap-2"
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
			class="absolute right-0 mt-2 w-64 bg-terminal-dark terminal-border shadow-xl z-50"
			role="menu"
			aria-orientation="vertical"
		>
			<div class="py-2">
				<!-- Preferences Section -->
				<div class="px-4 py-2 text-xs font-semibold text-terminal-muted uppercase tracking-wider font-terminal">
					Settings
				</div>

				<button
					on:click={openPreferences}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">⚙️</span>
					<div>
						<div class="font-medium">Preferences</div>
						<div class="text-xs text-terminal-muted">Customize features & modules</div>
					</div>
				</button>

				<!-- Divider -->
				<div class="border-t border-terminal-border my-2"></div>

				<!-- Configuration Section -->
				<div class="px-4 py-2 text-xs font-semibold text-terminal-muted uppercase tracking-wider font-terminal">
					Configuration
				</div>

				<button
					on:click={openStrategyManager}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">📋</span>
					<div>
						<div class="font-medium">Strategy Templates</div>
						<div class="text-xs text-terminal-muted">Manage trading strategies</div>
					</div>
				</button>

				<button
					on:click={openMistakeManager}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">⚠️</span>
					<div>
						<div class="font-medium">Mistake Taxonomy</div>
						<div class="text-xs text-terminal-muted">Track trading mistakes</div>
					</div>
				</button>

				<button
					on:click={openFeeTemplateManager}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">💰</span>
					<div>
						<div class="font-medium">Fee Templates</div>
						<div class="text-xs text-terminal-muted">Commission structures</div>
					</div>
				</button>

				<button
					on:click={openCSVImporter}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">📥</span>
					<div>
						<div class="font-medium">Data Import</div>
						<div class="text-xs text-terminal-muted">Import from CSV files</div>
					</div>
				</button>

				<button
					on:click={openHyperliquidWallet}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">🔗</span>
					<div>
						<div class="font-medium">Hyperliquid Wallets</div>
						<div class="text-xs text-terminal-muted">Track on-chain positions</div>
					</div>
				</button>

				<!-- Divider -->
				<div class="border-t border-terminal-border my-2"></div>

				<!-- Export Section -->
				<div class="px-4 py-2 text-xs font-semibold text-terminal-muted uppercase tracking-wider font-terminal">
					Export & Reports
				</div>

				<button
					on:click={exportToCSV}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">📊</span>
					<div>
						<div class="font-medium">Export to CSV</div>
						<div class="text-xs text-terminal-muted">Download trade data</div>
					</div>
				</button>

				<button
					on:click={backupDatabase}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-success">💾</span>
					<div>
						<div class="font-medium">Backup Database</div>
						<div class="text-xs text-terminal-muted">Save complete backup</div>
					</div>
				</button>

				<button
					on:click={generateReport}
					class="w-full text-left px-4 py-2 text-sm text-terminal-text hover:bg-terminal-black font-terminal flex items-center gap-3"
					role="menuitem"
				>
					<span class="text-primary">📄</span>
					<div>
						<div class="font-medium">Generate Report</div>
						<div class="text-xs text-terminal-muted">Coming soon</div>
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
<PreferencesModal
	bind:isOpen={showPreferences}
	on:preferencesUpdated={handlePreferencesUpdated}
/>