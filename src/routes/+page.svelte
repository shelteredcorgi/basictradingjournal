<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';
	import QuickAddModal from '$lib/components/QuickAddModal.svelte';
	import TradesTable from '$lib/components/TradesTable.svelte';
	import UnifiedAnalytics from '$lib/components/UnifiedAnalytics.svelte';
	import SettingsDropdown from '$lib/components/SettingsDropdown.svelte';
	import XPDisplay from '$lib/components/XPDisplay.svelte';
	import Onboarding from '$lib/components/Onboarding.svelte';

	let showQuickAdd = false;
	let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';
	let refreshKey = 0; // Used to trigger table refresh
	let analyticsExpanded = true;
	let showOnboarding = false;

	let userPreferences = {
		onboarding_completed: true,
		enable_xp_system: true,
		enable_hyperliquid: true,
		enable_nlp_quick_add: true,
		enable_prediction_markets: true,
		show_analytics_by_default: true
	};

	let stats = {
		totalTrades: 0,
		openTrades: 0,
		traditionMarkets: 0,
		predictionMarkets: 0
	};

	onMount(async () => {
		// Initialize database and load initial data - only in browser
		// Note: Database is also initialized in backend setup, but we call it here
		// to ensure it's ready before child components try to use it
		if (typeof window !== 'undefined') {
			try {
				await invoke('init_database');

				// Load user preferences
				const prefs = await invoke('get_user_preferences');
				userPreferences = prefs as typeof userPreferences;

				// Show onboarding if not completed
				if (!userPreferences.onboarding_completed) {
					showOnboarding = true;
				}

				// Set analytics expanded based on preferences
				analyticsExpanded = userPreferences.show_analytics_by_default;

				await loadStats();
			} catch (error) {
				console.error('Failed to initialize:', error);
			}
		}
	});

	function handleOnboardingComplete(event: CustomEvent) {
		userPreferences = event.detail;
		showOnboarding = false;
		analyticsExpanded = userPreferences.show_analytics_by_default;
	}

	function handlePreferencesUpdated(event: CustomEvent) {
		userPreferences = event.detail;
		analyticsExpanded = userPreferences.show_analytics_by_default;

		// Check if onboarding should be shown
		if (!userPreferences.onboarding_completed) {
			showOnboarding = true;
		}
	}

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
		<h1 class="text-3xl font-bold text-primary">TRADING TERMINAL</h1>
		<div class="flex items-center gap-4">
			<SettingsDropdown
				{marketTypeFilter}
				on:importComplete={handleImportComplete}
				on:preferencesUpdated={handlePreferencesUpdated}
			/>
			<button
				on:click={() => showQuickAdd = true}
				class="bg-primary hover:bg-primary px-4 py-2 terminal-border font-terminal transition-colors flex items-center gap-2"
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
					<p class="text-sm font-terminal text-terminal-muted">TOTAL TRADES</p>
					<p class="text-2xl font-bold text-terminal-text">{stats.totalTrades}</p>
				</div>
				<div class="text-2xl text-warning">[###]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-terminal-muted">OPEN POSITIONS</p>
					<p class="text-2xl font-bold text-warning">{stats.openTrades}</p>
				</div>
				<div class="text-2xl text-warning">[ O ]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-terminal-muted">TRADITIONAL</p>
					<p class="text-2xl font-bold text-primary">{stats.traditionMarkets}</p>
				</div>
				<div class="text-2xl text-success">[/\]</div>
			</div>
		</div>

		<div class="terminal-panel p-6">
			<div class="flex items-center justify-between">
				<div>
					<p class="text-sm font-terminal text-terminal-muted">PREDICTION</p>
					<p class="text-2xl font-bold text-primary">{stats.predictionMarkets}</p>
				</div>
				<div class="text-2xl text-primary">[?]</div>
			</div>
		</div>
	</div>

	<!-- XP Display (conditional) -->
	{#if userPreferences.enable_xp_system}
		<XPDisplay />
	{/if}

	<!-- Analytics Section -->
	<UnifiedAnalytics
		{marketTypeFilter}
		bind:isExpanded={analyticsExpanded}
	/>

	<!-- Trades Section -->
	<div class="terminal-panel p-6">
		<div class="flex justify-between items-center mb-6">
			<div>
				<h2 class="text-2xl font-bold text-terminal-text font-terminal">RECENT TRADES</h2>
				<p class="text-terminal-muted text-sm font-terminal">Latest trading activity and open positions</p>
			</div>
		</div>

		<!-- Filter Tabs -->
		<div class="flex gap-1 mb-6 bg-terminal-dark p-1 terminal-border w-fit">
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'all'
				? 'bg-primary text-terminal-black'
				: 'text-terminal-muted hover:text-terminal-text'}"
			on:click={() => marketTypeFilter = 'all'}
		>
			All Markets
		</button>
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'traditional'
				? 'bg-primary text-terminal-black'
				: 'text-terminal-muted hover:text-terminal-text'}"
			on:click={() => marketTypeFilter = 'traditional'}
		>
			[/\] Traditional
		</button>
		<button
			class="px-4 py-2 terminal-border font-terminal text-sm transition-colors {marketTypeFilter === 'prediction'
				? 'bg-primary text-terminal-black'
				: 'text-terminal-muted hover:text-terminal-text'}"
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
		enableNlp={userPreferences.enable_nlp_quick_add}
	/>

	<!-- Keyboard shortcut hint -->
	<div class="mt-8 text-center">
		<p class="text-sm text-terminal-muted font-terminal">
			Press <kbd class="bg-terminal-dark px-2 py-1 terminal-border text-xs text-warning">CMD+N</kbd> to quickly add a trade •
			<kbd class="bg-terminal-dark px-2 py-1 terminal-border text-xs text-warning">CMD+A</kbd> to toggle analytics
		</p>
	</div>
</div>

<!-- Onboarding Modal -->
{#if showOnboarding}
	<Onboarding on:complete={handleOnboardingComplete} />
{/if}