<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';

	export let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';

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

	let trades: TradeWithAsset[] = [];
	let loading = true;
	let error: string | null = null;
	let dbInitialized = false;

	onMount(async () => {
		// Ensure database is initialized first
		try {
			await invoke('init_database');
			dbInitialized = true;
			loadTrades();
		} catch (err) {
			console.error('Failed to initialize database:', err);
			error = 'Failed to initialize database. Please refresh the page.';
			loading = false;
		}
	});

	// Debounce filter changes to prevent excessive API calls
	let filterTimeout: NodeJS.Timeout;
	$: {
		if (typeof window !== 'undefined' && dbInitialized) {
			clearTimeout(filterTimeout);
			filterTimeout = setTimeout(() => {
				loadTrades();
			}, 150); // 150ms debounce to prevent excessive API calls
		}
	}

	async function loadTrades() {
		// Only load trades in browser environment and after DB init
		if (typeof window === 'undefined' || !dbInitialized) return;

		try {
			loading = true;
			error = null;

			const filter = marketTypeFilter === 'all' ? null : marketTypeFilter;
			// Limit to 50 trades for initial load (performance optimization)
			// Full list can be accessed via detail pages or search
			trades = await invoke<TradeWithAsset[]>('get_trades', {
				limit: 50,
				marketTypeFilter: filter
			});
		} catch (err) {
			error = err as string;
			console.error('Failed to load trades:', err);
		} finally {
			loading = false;
		}
	}

	function formatDate(dateString: string): string {
		return new Date(dateString).toLocaleDateString('en-US', {
			month: 'short',
			day: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function getDirectionColor(direction: string): string {
		switch (direction) {
			case 'long':
			case 'yes':
				return 'text-success';
			case 'short':
			case 'no':
				return 'text-danger';
			default:
				return 'text-terminal-muted';
		}
	}

	function getDirectionSymbol(direction: string): string {
		switch (direction) {
			case 'long':
				return '[+]';
			case 'short':
				return '[-]';
			case 'yes':
				return '[Y]';
			case 'no':
				return '[N]';
			default:
				return '[>]';
		}
	}

	function getStatusColor(trade: TradeWithAsset): string {
		return trade.closed_at ? 'text-terminal-muted' : 'text-warning';
	}

	function getStatusText(trade: TradeWithAsset): string {
		return trade.closed_at ? 'Closed' : 'Open';
	}

	function getMarketTypeColor(marketType: string): string {
		return marketType === 'prediction' ? 'text-primary' : 'text-primary';
	}

	function getMarketTypeSymbol(marketType: string): string {
		return marketType === 'prediction' ? '[?]' : '[M]';
	}
</script>

<div class="terminal-panel">
	<!-- Header -->
	<div class="px-6 py-4 border-b border-terminal-border">
		<div class="flex justify-between items-center">
			<h2 class="text-lg font-terminal text-terminal-text">RECENT TRADES</h2>
			<div class="flex items-center gap-2">
				<span class="text-sm text-terminal-muted font-terminal">
					{trades.length} TRADE{trades.length !== 1 ? 'S' : ''}
				</span>
				<button
					on:click={loadTrades}
					class="text-primary hover:text-primary text-sm font-terminal"
					disabled={loading}
				>
					{loading ? 'LOADING...' : 'REFRESH'}
				</button>
			</div>
		</div>
	</div>

	<!-- Table -->
	<div class="overflow-x-auto">
		{#if loading}
			<div class="px-6 py-8 text-center text-terminal-muted font-terminal">
				<div class="text-warning mb-2">[LOADING...]</div>
				LOADING TRADES...
			</div>
		{:else if error}
			<div class="px-6 py-8 text-center text-danger font-terminal">
				<div class="mb-2">[ERROR] FAILED TO LOAD TRADES</div>
				<div class="text-sm text-terminal-muted">{error}</div>
				<button
					on:click={loadTrades}
					class="mt-3 px-4 py-2 bg-danger hover:bg-primary text-terminal-black terminal-border text-sm font-terminal"
				>
					RETRY
				</button>
			</div>
		{:else if trades.length === 0}
			<div class="px-6 py-8 text-center text-terminal-muted font-terminal">
				<div class="text-4xl mb-4 text-warning">[NO DATA]</div>
				<div class="text-lg mb-2">NO TRADES YET</div>
				<div class="text-sm">Click "QUICK ADD" to log your first trade</div>
			</div>
		{:else}
			<table class="w-full font-terminal">
				<thead class="bg-terminal-dark">
					<tr class="text-left text-xs font-terminal text-terminal-muted uppercase tracking-wider border-b border-terminal-border">
						<th class="px-6 py-3">ASSET</th>
						<th class="px-6 py-3">TYPE</th>
						<th class="px-6 py-3">DIRECTION</th>
						<th class="px-6 py-3">POSITION</th>
						<th class="px-6 py-3">LEVERAGE</th>
						<th class="px-6 py-3">STATUS</th>
						<th class="px-6 py-3">OPENED</th>
						<th class="px-6 py-3">ACTIONS</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-terminal-border">
					{#each trades as trade (trade.id)}
						<tr class="hover:bg-terminal-dark transition-colors cursor-pointer">
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<div class="text-sm font-terminal text-terminal-text">
										{trade.symbol}
									</div>
									<div class="text-xs text-terminal-muted ml-2 font-terminal">
										{trade.asset_type.toUpperCase()}
									</div>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<span class="text-lg mr-1 text-warning font-terminal">{getMarketTypeSymbol(trade.market_type)}</span>
									<span class="text-sm {getMarketTypeColor(trade.market_type)} uppercase font-terminal">
										{trade.market_type}
									</span>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<span class="text-lg mr-2 font-terminal">{getDirectionSymbol(trade.direction)}</span>
									<span class="text-sm {getDirectionColor(trade.direction)} font-terminal uppercase">
										{trade.direction}
									</span>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="text-sm text-terminal-text font-terminal">
									{#if trade.current_position_size && trade.avg_entry_price}
										<div class="font-terminal">{trade.current_position_size} @ ${trade.avg_entry_price.toFixed(2)}</div>
										{#if trade.liquidation_price}
											<div class="text-xs text-danger font-terminal">LIQ: ${trade.liquidation_price.toFixed(2)}</div>
										{/if}
									{:else}
										<span class="text-terminal-muted font-terminal">---</span>
									{/if}
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="text-sm font-terminal">
									{#if trade.leverage}
										<span class="px-2 py-1 bg-primary text-terminal-black terminal-border text-xs font-terminal">
											{trade.leverage}X
										</span>
									{:else}
										<span class="text-terminal-muted font-terminal">SPOT</span>
									{/if}
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<span class="px-2 py-1 text-xs font-terminal {getStatusColor(trade)} bg-terminal-dark terminal-border">
									{getStatusText(trade).toUpperCase()}
								</span>
							</td>
							<td class="px-6 py-4 whitespace-nowrap text-sm text-terminal-muted font-terminal">
								{formatDate(trade.opened_at)}
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<a
									href="/trade/{trade.id}"
									class="text-primary hover:text-primary transition-colors font-terminal text-sm"
									on:click|stopPropagation
								>
									VIEW DETAILS >
								</a>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>
</div>