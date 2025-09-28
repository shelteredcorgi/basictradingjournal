<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';
	import QuickAddModal from '$lib/components/QuickAddModal.svelte';
	import TradesTable from '$lib/components/TradesTable.svelte';
	import UnifiedAnalytics from '$lib/components/UnifiedAnalytics.svelte';
	import SettingsDropdown from '$lib/components/SettingsDropdown.svelte';
	import XPDisplay from '$lib/components/XPDisplay.svelte';

	let showQuickAdd = false;
	let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';
	let refreshKey = 0; // Used to trigger table refresh
	let analyticsExpanded = true;

	let stats = {
		totalTrades: 0,
		openTrades: 0,
		traditionMarkets: 0,
		predictionMarkets: 0
	};

	onMount(async () => {
		// Initialize database and load initial data - only in browser
		if (typeof window !== 'undefined') {
			try {
				await invoke('init_database');
				await loadStats();
			} catch (error) {
				console.error('Failed to initialize:', error);
			}
		}
	});

	interface TradeWithAsset {
		id: number;
		asset_id: number;
		symbol: string;
		asset_type: string;
		opened_at: string;
		closed_at: string | null;
		direction: string;
		strategy_id: number | null;
		notes: string | null;
		market_type: string;
		leverage: number | null;
		avg_entry_price: number | null;
		current_position_size: number | null;
		liquidation_price: number | null;
		created_at: string;
		updated_at: string;
	}

	async function loadStats() {
		// Only load stats in browser environment
		if (typeof window === 'undefined') return;

		try {
			// Single optimized API call that gets trades and aggregated stats
			const [trades, aggregatedStats] = await invoke<[TradeWithAsset[], [number, number, number, number]]>('get_trades_with_stats', { marketTypeFilter: null });

			stats.totalTrades = aggregatedStats[0];
			stats.openTrades = aggregatedStats[1];
			stats.traditionMarkets = aggregatedStats[2];
			stats.predictionMarkets = aggregatedStats[3];
		} catch (error) {
			console.error('Failed to load stats:', error);
		}
	}

	function handleTradeCreated() {
		loadStats();
		refreshKey++; // Trigger table refresh
	}

	function handleImportComplete() {
		loadStats();
		refreshKey++; // Trigger table refresh
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.metaKey && event.key === 'n') {
			event.preventDefault();
			showQuickAdd = true;
		} else if (event.metaKey && event.key === 'a') {
			event.preventDefault();
			analyticsExpanded = !analyticsExpanded;
		}
	}
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="min-h-screen w-full px-6 py-8">
	<!-- Header -->
	<div class="flex justify-between items-center mb-8">
		<h1 class="text-3xl font-bold text-bloomberg-orange">TRADING TERMINAL</h1>
		<div class="flex items-center gap-4">
			<SettingsDropdown
				{marketTypeFilter}
				on:importComplete={handleImportComplete}
			/>
			<button
				on:click={() => showQuickAdd = true}
				class="bg-bloomberg-blue hover:bg-bloomberg-orange px-4 py-2 terminal-border font-terminal transition-colors flex items-center gap-2"
			>
				<span>+</span>
				Quick Add
			</button>
		</div>
	</div>

	<!-- Stats Cards -->
	<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-bloomberg-gray">TOTAL TRADES</p>
					<p class="text-2xl font-bold text-bloomberg-white">{stats.totalTrades}</p>
				</div>
				<div class="text-2xl text-bloomberg-amber">[###]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-bloomberg-gray">OPEN POSITIONS</p>
					<p class="text-2xl font-bold text-bloomberg-amber">{stats.openTrades}</p>
				</div>
				<div class="text-2xl text-bloomberg-amber">[ O ]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-bloomberg-gray">TRADITIONAL</p>
					<p class="text-2xl font-bold text-bloomberg-blue">{stats.traditionMarkets}</p>
				</div>
				<div class="text-2xl text-bloomberg-green">[/\]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-bloomberg-gray">PREDICTION</p>
					<p class="text-2xl font-bold text-bloomberg-orange">{stats.predictionMarkets}</p>
				</div>
				<div class="text-2xl text-bloomberg-orange">[?]</div>
			</div>
		</div>
	</div>

	<!-- XP Display -->
	<XPDisplay />

	<!-- Analytics Section -->
	<UnifiedAnalytics
		{marketTypeFilter}
		bind:isExpanded={analyticsExpanded}
	/>

	<!-- Trades Section -->
	<div class="terminal-panel p-6">
		<div class="flex justify-between items-center mb-6">
			<div>
				<h2 class="text-2xl font-bold text-bloomberg-white font-terminal">RECENT TRADES</h2>
				<p class="text-bloomberg-gray text-sm font-terminal">Latest trading activity and open positions</p>
			</div>
		</div>

		<!-- Filter Tabs -->
		<div class="flex gap-1 mb-6 bg-terminal-dark p-1 terminal-border w-fit">
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'all'
				? 'bg-bloomberg-blue text-terminal-black'
				: 'text-bloomberg-gray hover:text-bloomberg-white'}"
			on:click={() => marketTypeFilter = 'all'}
		>
			All Markets
		</button>
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'traditional'
				? 'bg-bloomberg-blue text-terminal-black'
				: 'text-bloomberg-gray hover:text-bloomberg-white'}"
			on:click={() => marketTypeFilter = 'traditional'}
		>
			[/\] Traditional
		</button>
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'prediction'
				? 'bg-bloomberg-orange text-terminal-black'
				: 'text-bloomberg-gray hover:text-bloomberg-white'}"
			on:click={() => marketTypeFilter = 'prediction'}
		>
			[?] Prediction
		</button>
		</div>

		<!-- Trades Table -->
		{#key refreshKey}
			<TradesTable {marketTypeFilter} />
		{/key}
	</div>

	<!-- Quick Add Modal -->
	<QuickAddModal
		bind:isOpen={showQuickAdd}
		on:tradeCreated={handleTradeCreated}
	/>

	<!-- Keyboard shortcut hint -->
	<div class="mt-8 text-center">
		<p class="text-sm text-bloomberg-gray font-terminal">
			Press <kbd class="bg-terminal-dark px-2 py-1 terminal-border text-xs text-bloomberg-amber">CMD+N</kbd> to quickly add a trade •
			<kbd class="bg-terminal-dark px-2 py-1 terminal-border text-xs text-bloomberg-amber">CMD+A</kbd> to toggle analytics
		</p>
	</div>

	<!-- Phase Status -->
	<div class="mt-8 text-center text-sm text-bloomberg-gray terminal-border border-t pt-6 font-terminal">
		<p class="text-bloomberg-green font-terminal">Phase 2: Price Engine - Completed [OK]</p>
		<p class="text-bloomberg-amber font-terminal">Phase 7: Bloomberg Terminal Theme - In Progress [WIP]</p>
		<p class="font-terminal">Price Providers [OK] • Background Refresh [OK] • Analytics Dashboard [OK] • Terminal Theme [WIP]</p>
	</div>
</div>