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
		created_at: string;
		updated_at: string;
	}

	let trades: TradeWithAsset[] = [];
	let loading = true;
	let error: string | null = null;

	onMount(() => {
		loadTrades();
	});

	$: {
		// Only reload trades when filter changes and we're in the browser
		if (typeof window !== 'undefined') {
			loadTrades();
		}
	}

	async function loadTrades() {
		// Only load trades in browser environment
		if (typeof window === 'undefined') return;

		try {
			loading = true;
			error = null;

			const filter = marketTypeFilter === 'all' ? null : marketTypeFilter;
			trades = await invoke<TradeWithAsset[]>('get_trades', {
				limit: 100,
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
				return 'text-green-400';
			case 'short':
			case 'no':
				return 'text-red-400';
			default:
				return 'text-gray-400';
		}
	}

	function getDirectionEmoji(direction: string): string {
		switch (direction) {
			case 'long':
				return '📈';
			case 'short':
				return '📉';
			case 'yes':
				return '✅';
			case 'no':
				return '❌';
			default:
				return '➡️';
		}
	}

	function getStatusColor(trade: TradeWithAsset): string {
		return trade.closed_at ? 'text-gray-500' : 'text-yellow-400';
	}

	function getStatusText(trade: TradeWithAsset): string {
		return trade.closed_at ? 'Closed' : 'Open';
	}

	function getMarketTypeColor(marketType: string): string {
		return marketType === 'prediction' ? 'text-purple-400' : 'text-blue-400';
	}

	function getMarketTypeEmoji(marketType: string): string {
		return marketType === 'prediction' ? '🔮' : '📊';
	}
</script>

<div class="bg-gray-800 rounded-lg">
	<!-- Header -->
	<div class="px-6 py-4 border-b border-gray-700">
		<div class="flex justify-between items-center">
			<h2 class="text-lg font-semibold text-white">Recent Trades</h2>
			<div class="flex items-center gap-2">
				<span class="text-sm text-gray-400">
					{trades.length} trade{trades.length !== 1 ? 's' : ''}
				</span>
				<button
					on:click={loadTrades}
					class="text-blue-400 hover:text-blue-300 text-sm"
					disabled={loading}
				>
					{loading ? 'Loading...' : 'Refresh'}
				</button>
			</div>
		</div>
	</div>

	<!-- Table -->
	<div class="overflow-x-auto">
		{#if loading}
			<div class="px-6 py-8 text-center text-gray-400">
				<div class="animate-spin w-6 h-6 border-2 border-blue-500 border-t-transparent rounded-full mx-auto mb-2"></div>
				Loading trades...
			</div>
		{:else if error}
			<div class="px-6 py-8 text-center text-red-400">
				<div class="mb-2">❌ Failed to load trades</div>
				<div class="text-sm text-gray-400">{error}</div>
				<button
					on:click={loadTrades}
					class="mt-3 px-4 py-2 bg-red-600 hover:bg-red-700 text-white rounded text-sm"
				>
					Retry
				</button>
			</div>
		{:else if trades.length === 0}
			<div class="px-6 py-8 text-center text-gray-400">
				<div class="text-4xl mb-4">📊</div>
				<div class="text-lg mb-2">No trades yet</div>
				<div class="text-sm">Click "Quick Add" to log your first trade</div>
			</div>
		{:else}
			<table class="w-full">
				<thead class="bg-gray-750">
					<tr class="text-left text-xs font-medium text-gray-400 uppercase tracking-wider">
						<th class="px-6 py-3">Asset</th>
						<th class="px-6 py-3">Type</th>
						<th class="px-6 py-3">Direction</th>
						<th class="px-6 py-3">Status</th>
						<th class="px-6 py-3">Opened</th>
						<th class="px-6 py-3">Notes</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-gray-700">
					{#each trades as trade (trade.id)}
						<tr class="hover:bg-gray-750 transition-colors cursor-pointer">
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<div class="text-sm font-medium text-white">
										{trade.symbol}
									</div>
									<div class="text-xs text-gray-400 ml-2">
										{trade.asset_type.toUpperCase()}
									</div>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<span class="text-lg mr-1">{getMarketTypeEmoji(trade.market_type)}</span>
									<span class="text-sm {getMarketTypeColor(trade.market_type)} capitalize">
										{trade.market_type}
									</span>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<div class="flex items-center">
									<span class="text-lg mr-2">{getDirectionEmoji(trade.direction)}</span>
									<span class="text-sm {getDirectionColor(trade.direction)} font-medium uppercase">
										{trade.direction}
									</span>
								</div>
							</td>
							<td class="px-6 py-4 whitespace-nowrap">
								<span class="px-2 py-1 text-xs font-medium {getStatusColor(trade)} bg-gray-700 rounded-full">
									{getStatusText(trade)}
								</span>
							</td>
							<td class="px-6 py-4 whitespace-nowrap text-sm text-gray-300">
								{formatDate(trade.opened_at)}
							</td>
							<td class="px-6 py-4">
								<div class="text-sm text-gray-300 max-w-xs truncate">
									{trade.notes || '—'}
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	</div>
</div>