<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';
	import QuickAddModal from '$lib/components/QuickAddModal.svelte';
	import TradesTable from '$lib/components/TradesTable.svelte';

	let showQuickAdd = false;
	let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';
	let refreshKey = 0; // Used to trigger table refresh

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
		created_at: string;
		updated_at: string;
	}

	async function loadStats() {
		// Only load stats in browser environment
		if (typeof window === 'undefined') return;

		try {
			const allTrades = await invoke<TradeWithAsset[]>('get_trades', { limit: null, marketTypeFilter: null });
			const traditionalTrades = await invoke<TradeWithAsset[]>('get_trades', { limit: null, marketTypeFilter: 'traditional' });
			const predictionTrades = await invoke<TradeWithAsset[]>('get_trades', { limit: null, marketTypeFilter: 'prediction' });

			stats.totalTrades = allTrades.length;
			stats.traditionMarkets = traditionalTrades.length;
			stats.predictionMarkets = predictionTrades.length;
			stats.openTrades = allTrades.filter((trade: TradeWithAsset) => !trade.closed_at).length;
		} catch (error) {
			console.error('Failed to load stats:', error);
		}
	}

	function handleTradeCreated() {
		loadStats();
		refreshKey++; // Trigger table refresh
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.metaKey && event.key === 'n') {
			event.preventDefault();
			showQuickAdd = true;
		}
	}
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="min-h-screen w-full px-6 py-8">
	<!-- Header -->
	<div class="flex justify-between items-center mb-8">
		<h1 class="text-3xl font-bold text-blue-400">Basic Trading Journal</h1>
		<div class="flex items-center gap-4">
			<button
				on:click={() => showQuickAdd = true}
				class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors flex items-center gap-2"
			>
				<span>+</span>
				Quick Add
			</button>
		</div>
	</div>

	<!-- Stats Cards -->
	<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
		<div class="bg-gray-800 p-6 rounded-lg">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-medium text-gray-400">Total Trades</p>
					<p class="text-2xl font-bold text-white">{stats.totalTrades}</p>
				</div>
				<div class="text-2xl">📊</div>
			</div>
		</div>

		<div class="bg-gray-800 p-6 rounded-lg">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-medium text-gray-400">Open Positions</p>
					<p class="text-2xl font-bold text-yellow-400">{stats.openTrades}</p>
				</div>
				<div class="text-2xl">🔄</div>
			</div>
		</div>

		<div class="bg-gray-800 p-6 rounded-lg">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-medium text-gray-400">Traditional</p>
					<p class="text-2xl font-bold text-blue-400">{stats.traditionMarkets}</p>
				</div>
				<div class="text-2xl">📈</div>
			</div>
		</div>

		<div class="bg-gray-800 p-6 rounded-lg">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-medium text-gray-400">Prediction</p>
					<p class="text-2xl font-bold text-purple-400">{stats.predictionMarkets}</p>
				</div>
				<div class="text-2xl">🔮</div>
			</div>
		</div>
	</div>

	<!-- Filter Tabs -->
	<div class="flex gap-1 mb-6 bg-gray-800 p-1 rounded-lg w-fit">
		<button
			class="px-4 py-2 rounded font-medium text-sm transition-colors {marketTypeFilter === 'all'
				? 'bg-blue-600 text-white'
				: 'text-gray-300 hover:text-white'}"
			on:click={() => marketTypeFilter = 'all'}
		>
			All Markets
		</button>
		<button
			class="px-4 py-2 rounded font-medium text-sm transition-colors {marketTypeFilter === 'traditional'
				? 'bg-blue-600 text-white'
				: 'text-gray-300 hover:text-white'}"
			on:click={() => marketTypeFilter = 'traditional'}
		>
			📈 Traditional
		</button>
		<button
			class="px-4 py-2 rounded font-medium text-sm transition-colors {marketTypeFilter === 'prediction'
				? 'bg-purple-600 text-white'
				: 'text-gray-300 hover:text-white'}"
			on:click={() => marketTypeFilter = 'prediction'}
		>
			🔮 Prediction
		</button>
	</div>

	<!-- Trades Table -->
	{#key refreshKey}
		<TradesTable {marketTypeFilter} />
	{/key}

	<!-- Quick Add Modal -->
	<QuickAddModal
		bind:isOpen={showQuickAdd}
		on:tradeCreated={handleTradeCreated}
	/>

	<!-- Keyboard shortcut hint -->
	<div class="mt-8 text-center">
		<p class="text-sm text-gray-500">
			Press <kbd class="bg-gray-700 px-2 py-1 rounded text-xs">Cmd+N</kbd> to quickly add a trade
		</p>
	</div>

	<!-- Phase Status -->
	<div class="mt-8 text-center text-sm text-gray-400 border-t border-gray-700 pt-6">
		<p class="text-green-400 font-medium">Phase 1: MVP Input & Storage - In Progress 🚧</p>
		<p>Database ✅ • Quick Add Modal ✅ • Trades Table ✅</p>
	</div>
</div>