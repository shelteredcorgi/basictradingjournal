<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { goto } from '$app/navigation';

	interface Strategy {
		id: number;
		name: string;
		description: string | null;
		market_type: string;
		default_position_size: number | null;
		default_stop_loss: number | null;
		default_take_profit: number | null;
		tags: string | null;
		created_at: string;
		updated_at: string;
	}

	interface MistakeCategory {
		id: number;
		name: string;
		description: string | null;
		severity: string;
		color: string | null;
		created_at: string;
	}

	interface TradeMistake {
		id: number;
		trade_id: number;
		category_id: number;
		description: string | null;
		impact_amount: number | null;
		created_at: string;
	}

	interface TradeMistakeWithCategory {
		mistake: TradeMistake;
		category: MistakeCategory;
	}

	interface TradeMetrics {
		id: number;
		trade_id: number;
		mae: number | null; // Maximum Adverse Excursion
		mfe: number | null; // Maximum Favorable Excursion
		entry_efficiency: number | null; // How close to optimal entry
		exit_efficiency: number | null; // How close to optimal exit
		hold_time_minutes: number | null;
		calculated_at: string;
	}

	interface TradeTag {
		id: number;
		name: string;
		color: string | null;
		created_at: string;
	}

	interface TradeLeg {
		id: number;
		trade_id: number;
		side: string; // "buy", "sell"
		qty: number;
		price: number;
		at: string;
		fees: number | null;
		created_at: string;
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

	interface TradeWithDetails {
		trade: TradeWithAsset;
		legs: TradeLeg[];
		strategy: Strategy | null;
		mistakes: TradeMistakeWithCategory[];
		metrics: TradeMetrics | null;
		tags: TradeTag[];
	}

	let tradeDetails: TradeWithDetails | null = null;
	let loading = true;
	let error: string | null = null;
	let showMetricsForm = false;

	// Metrics form data
	let metricsForm = {
		mae: null as number | null,
		mfe: null as number | null,
		entry_efficiency: null as number | null,
		exit_efficiency: null as number | null,
		hold_time_minutes: null as number | null,
	};

	$: tradeId = parseInt($page.params.id || '0');

	onMount(async () => {
		await loadTradeDetails();
	});

	async function loadTradeDetails() {
		loading = true;
		error = null;
		try {
			tradeDetails = await invoke<TradeWithDetails>('get_trade_with_details', {
				tradeId: tradeId
			});

			// Initialize metrics form if metrics exist
			if (tradeDetails?.metrics) {
				metricsForm = {
					mae: tradeDetails.metrics.mae,
					mfe: tradeDetails.metrics.mfe,
					entry_efficiency: tradeDetails.metrics.entry_efficiency,
					exit_efficiency: tradeDetails.metrics.exit_efficiency,
					hold_time_minutes: tradeDetails.metrics.hold_time_minutes,
				};
			}
		} catch (err) {
			error = `Failed to load trade details: ${err}`;
			console.error(error);
		} finally {
			loading = false;
		}
	}

	async function saveMetrics() {
		try {
			await invoke('update_trade_metrics', {
				tradeId: tradeId,
				mae: metricsForm.mae,
				mfe: metricsForm.mfe,
				entryEfficiency: metricsForm.entry_efficiency,
				exitEfficiency: metricsForm.exit_efficiency,
				holdTimeMinutes: metricsForm.hold_time_minutes,
			});

			showMetricsForm = false;
			await loadTradeDetails(); // Reload to get updated data
		} catch (err) {
			alert(`Failed to save metrics: ${err}`);
		}
	}

	function calculatePnL(legs: TradeLeg[]): { gross: number; net: number; fees: number } {
		let position = 0;
		let totalCost = 0;
		let totalFees = 0;
		let realizedPnl = 0;

		for (const leg of legs) {
			totalFees += leg.fees || 0;

			if (leg.side === 'buy') {
				position += leg.qty;
				totalCost += leg.qty * leg.price;
			} else if (leg.side === 'sell') {
				if (position > 0) {
					const avgCostPerShare = totalCost / position;
					const sharesSold = Math.min(leg.qty, position);
					const proceeds = sharesSold * leg.price;
					const cost = sharesSold * avgCostPerShare;

					realizedPnl += proceeds - cost;
					position -= sharesSold;
					totalCost -= sharesSold * avgCostPerShare;
				}
			}
		}

		return {
			gross: realizedPnl,
			net: realizedPnl - totalFees,
			fees: totalFees
		};
	}

	function formatCurrency(value: number): string {
		return new Intl.NumberFormat('en-US', {
			style: 'currency',
			currency: 'USD',
			minimumFractionDigits: 2,
		}).format(value);
	}

	function formatPercentage(value: number): string {
		return new Intl.NumberFormat('en-US', {
			style: 'percent',
			minimumFractionDigits: 1,
			maximumFractionDigits: 1,
		}).format(value / 100);
	}

	function formatDuration(minutes: number | null): string {
		if (minutes === null) return 'N/A';

		const hours = Math.floor(minutes / 60);
		const mins = minutes % 60;

		if (hours === 0) return `${mins}m`;
		if (mins === 0) return `${hours}h`;
		return `${hours}h ${mins}m`;
	}

	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'low': return '#10B981';
			case 'medium': return '#F59E0B';
			case 'high': return '#EF4444';
			case 'critical': return '#7C2D12';
			default: return '#6B7280';
		}
	}
</script>

<svelte:head>
	<title>Trade {tradeId} - Trading Journal</title>
</svelte:head>

<div class="min-h-screen w-full px-6 py-8">
	<!-- Header -->
	<div class="flex justify-between items-center mb-8">
		<div>
			<h1 class="text-3xl font-bold text-blue-400">Trade Details</h1>
			<p class="text-gray-400 mt-2">Trade ID: {tradeId}</p>
		</div>
		<div class="flex items-center gap-4">
			<button
				on:click={() => goto('/')}
				class="bg-gray-600 hover:bg-gray-700 px-4 py-2 rounded font-medium transition-colors"
			>
				← Back to Trades
			</button>
		</div>
	</div>

	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-400"></div>
		</div>
	{:else if error}
		<div class="bg-red-900 bg-opacity-30 border border-red-600 rounded-lg p-6 text-center">
			<h3 class="text-lg font-medium text-red-400 mb-2">Error</h3>
			<p class="text-red-300">{error}</p>
		</div>
	{:else if tradeDetails}
		{@const pnl = calculatePnL(tradeDetails.legs)}

		<!-- Trade Overview -->
		<div class="bg-gray-800 p-6 rounded-lg mb-8">
			<div class="grid grid-cols-1 md:grid-cols-4 gap-6">
				<!-- Basic Info -->
				<div>
					<h3 class="text-lg font-semibold text-white mb-4">Basic Information</h3>
					<div class="space-y-3">
						<div>
							<span class="text-gray-400">Symbol:</span>
							<span class="text-white ml-2 font-medium">{tradeDetails.trade.symbol}</span>
							<span class="px-2 py-1 rounded text-xs ml-2 {tradeDetails.trade.market_type === 'prediction' ? 'bg-purple-600' : 'bg-blue-600'}">
								{tradeDetails.trade.market_type === 'prediction' ? '🔮' : '📈'}
							</span>
						</div>
						<div>
							<span class="text-gray-400">Direction:</span>
							<span class="text-white ml-2">{tradeDetails.trade.direction}</span>
						</div>
						<div>
							<span class="text-gray-400">Status:</span>
							<span class="px-2 py-1 rounded text-xs ml-2 {tradeDetails.trade.closed_at ? 'bg-gray-600' : 'bg-green-600'}">
								{tradeDetails.trade.closed_at ? 'Closed' : 'Open'}
							</span>
						</div>
						<div>
							<span class="text-gray-400">Opened:</span>
							<span class="text-white ml-2">{new Date(tradeDetails.trade.opened_at).toLocaleString()}</span>
						</div>
						{#if tradeDetails.trade.closed_at}
							<div>
								<span class="text-gray-400">Closed:</span>
								<span class="text-white ml-2">{new Date(tradeDetails.trade.closed_at).toLocaleString()}</span>
							</div>
						{/if}
					</div>
				</div>

				<!-- Position Summary -->
				<div>
					<h3 class="text-lg font-semibold text-white mb-4">Position Summary</h3>
					<div class="space-y-3">
						{#if tradeDetails.trade.current_position_size && tradeDetails.trade.avg_entry_price}
							<div>
								<span class="text-gray-400">Size:</span>
								<span class="text-white ml-2 font-medium">{tradeDetails.trade.current_position_size}</span>
							</div>
							<div>
								<span class="text-gray-400">Avg Entry:</span>
								<span class="text-white ml-2">${tradeDetails.trade.avg_entry_price.toFixed(2)}</span>
							</div>
							{#if tradeDetails.trade.leverage}
								<div>
									<span class="text-gray-400">Leverage:</span>
									<span class="px-2 py-1 bg-orange-600 text-white rounded text-xs ml-2 font-medium">
										{tradeDetails.trade.leverage}x
									</span>
								</div>
							{/if}
							{#if tradeDetails.trade.liquidation_price}
								<div>
									<span class="text-gray-400">Liquidation:</span>
									<span class="text-red-400 ml-2 font-medium">${tradeDetails.trade.liquidation_price.toFixed(2)}</span>
								</div>
							{/if}
						{:else}
							<div class="text-gray-400 text-sm">
								Position data will be calculated from individual legs
							</div>
						{/if}
					</div>
				</div>

				<!-- P&L -->
				<div>
					<h3 class="text-lg font-semibold text-white mb-4">Performance</h3>
					<div class="space-y-3">
						<div>
							<span class="text-gray-400">Gross P&L:</span>
							<span class="ml-2 font-medium {pnl.gross >= 0 ? 'text-green-400' : 'text-red-400'}">
								{formatCurrency(pnl.gross)}
							</span>
						</div>
						<div>
							<span class="text-gray-400">Fees:</span>
							<span class="text-red-400 ml-2">{formatCurrency(pnl.fees)}</span>
						</div>
						<div>
							<span class="text-gray-400">Net P&L:</span>
							<span class="ml-2 font-bold text-lg {pnl.net >= 0 ? 'text-green-400' : 'text-red-400'}">
								{formatCurrency(pnl.net)}
							</span>
						</div>
					</div>
				</div>

				<!-- Strategy -->
				<div>
					<h3 class="text-lg font-semibold text-white mb-4">Strategy & Notes</h3>
					<div class="space-y-3">
						{#if tradeDetails.strategy}
							<div>
								<span class="text-gray-400">Strategy:</span>
								<span class="text-blue-400 ml-2">{tradeDetails.strategy.name}</span>
							</div>
						{/if}
						{#if tradeDetails.trade.notes}
							<div>
								<span class="text-gray-400">Notes:</span>
								<p class="text-white mt-1">{tradeDetails.trade.notes}</p>
							</div>
						{/if}
					</div>
				</div>
			</div>
		</div>

		<!-- Trade Legs Timeline -->
		<div class="bg-gray-800 p-6 rounded-lg mb-8">
			<h3 class="text-lg font-semibold text-white mb-4">Trade Legs</h3>
			<div class="space-y-3">
				{#each tradeDetails.legs as leg, i}
					<div class="flex items-center justify-between p-3 bg-gray-700 rounded">
						<div class="flex items-center gap-4">
							<span class="text-sm text-gray-400">#{i + 1}</span>
							<span class="px-2 py-1 rounded text-xs font-medium {leg.side === 'buy' ? 'bg-green-600' : 'bg-red-600'}">
								{leg.side.toUpperCase()}
							</span>
							<span class="text-white">{leg.qty} shares @ {formatCurrency(leg.price)}</span>
							{#if leg.fees}
								<span class="text-gray-400">Fee: {formatCurrency(leg.fees)}</span>
							{/if}
						</div>
						<span class="text-gray-400 text-sm">{new Date(leg.at).toLocaleString()}</span>
					</div>
				{/each}
			</div>
		</div>

		<!-- MAE/MFE Metrics -->
		<div class="bg-gray-800 p-6 rounded-lg mb-8">
			<div class="flex justify-between items-center mb-4">
				<h3 class="text-lg font-semibold text-white">Advanced Metrics</h3>
				<button
					on:click={() => showMetricsForm = !showMetricsForm}
					class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors"
				>
					{showMetricsForm ? 'Cancel' : tradeDetails.metrics ? 'Edit Metrics' : 'Add Metrics'}
				</button>
			</div>

			{#if showMetricsForm}
				<!-- Metrics Form -->
				<div class="bg-gray-700 p-4 rounded-lg">
					<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 mb-4">
						<div>
							<label for="mae" class="block text-sm font-medium text-gray-300 mb-1">
								MAE (Maximum Adverse Excursion)
							</label>
							<div class="relative">
								<input
									id="mae"
									type="number"
									step="0.01"
									bind:value={metricsForm.mae}
									class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
									placeholder="0.00"
								/>
								<span class="absolute right-3 top-2 text-gray-400 text-sm">$</span>
							</div>
						</div>

						<div>
							<label for="mfe" class="block text-sm font-medium text-gray-300 mb-1">
								MFE (Maximum Favorable Excursion)
							</label>
							<div class="relative">
								<input
									id="mfe"
									type="number"
									step="0.01"
									bind:value={metricsForm.mfe}
									class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
									placeholder="0.00"
								/>
								<span class="absolute right-3 top-2 text-gray-400 text-sm">$</span>
							</div>
						</div>

						<div>
							<label for="hold_time" class="block text-sm font-medium text-gray-300 mb-1">
								Hold Time (minutes)
							</label>
							<input
								id="hold_time"
								type="number"
								bind:value={metricsForm.hold_time_minutes}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="60"
							/>
						</div>

						<div>
							<label for="entry_eff" class="block text-sm font-medium text-gray-300 mb-1">
								Entry Efficiency (%)
							</label>
							<input
								id="entry_eff"
								type="number"
								step="0.1"
								min="0"
								max="100"
								bind:value={metricsForm.entry_efficiency}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="75.0"
							/>
						</div>

						<div>
							<label for="exit_eff" class="block text-sm font-medium text-gray-300 mb-1">
								Exit Efficiency (%)
							</label>
							<input
								id="exit_eff"
								type="number"
								step="0.1"
								min="0"
								max="100"
								bind:value={metricsForm.exit_efficiency}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="80.0"
							/>
						</div>
					</div>

					<div class="flex gap-3">
						<button
							on:click={saveMetrics}
							class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors"
						>
							Save Metrics
						</button>
						<button
							on:click={() => showMetricsForm = false}
							class="bg-gray-600 hover:bg-gray-700 px-4 py-2 rounded font-medium transition-colors"
						>
							Cancel
						</button>
					</div>
				</div>
			{:else if tradeDetails.metrics}
				<!-- Display Metrics -->
				<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-6">
					<div class="text-center">
						<div class="text-2xl font-bold text-red-400">
							{tradeDetails.metrics.mae ? formatCurrency(tradeDetails.metrics.mae) : 'N/A'}
						</div>
						<div class="text-sm text-gray-400">MAE</div>
						<div class="text-xs text-gray-500">Max Adverse Excursion</div>
					</div>

					<div class="text-center">
						<div class="text-2xl font-bold text-green-400">
							{tradeDetails.metrics.mfe ? formatCurrency(tradeDetails.metrics.mfe) : 'N/A'}
						</div>
						<div class="text-sm text-gray-400">MFE</div>
						<div class="text-xs text-gray-500">Max Favorable Excursion</div>
					</div>

					<div class="text-center">
						<div class="text-2xl font-bold text-blue-400">
							{formatDuration(tradeDetails.metrics.hold_time_minutes)}
						</div>
						<div class="text-sm text-gray-400">Hold Time</div>
						<div class="text-xs text-gray-500">Duration in market</div>
					</div>

					<div class="text-center">
						<div class="text-2xl font-bold text-yellow-400">
							{tradeDetails.metrics.entry_efficiency ? formatPercentage(tradeDetails.metrics.entry_efficiency) : 'N/A'}
						</div>
						<div class="text-sm text-gray-400">Entry Efficiency</div>
						<div class="text-xs text-gray-500">Timing quality</div>
					</div>

					<div class="text-center">
						<div class="text-2xl font-bold text-purple-400">
							{tradeDetails.metrics.exit_efficiency ? formatPercentage(tradeDetails.metrics.exit_efficiency) : 'N/A'}
						</div>
						<div class="text-sm text-gray-400">Exit Efficiency</div>
						<div class="text-xs text-gray-500">Exit timing quality</div>
					</div>
				</div>
			{:else}
				<div class="text-center py-8">
					<div class="text-gray-400 mb-4">
						<svg class="w-12 h-12 mx-auto mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
							<path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z" />
						</svg>
					</div>
					<h4 class="text-lg font-medium text-gray-300 mb-2">No metrics recorded</h4>
					<p class="text-gray-400 mb-4">Add MAE, MFE, and timing metrics to track trade efficiency</p>
					<button
						on:click={() => showMetricsForm = true}
						class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors"
					>
						Add Metrics
					</button>
				</div>
			{/if}
		</div>

		<!-- Mistakes -->
		{#if tradeDetails.mistakes.length > 0}
			<div class="bg-gray-800 p-6 rounded-lg mb-8">
				<h3 class="text-lg font-semibold text-white mb-4">Mistakes & Lessons</h3>
				<div class="space-y-3">
					{#each tradeDetails.mistakes as mistakeWithCategory}
						<div class="p-3 bg-gray-700 rounded border-l-4" style="border-left-color: {mistakeWithCategory.category.color || getSeverityColor(mistakeWithCategory.category.severity)}">
							<div class="flex items-start justify-between">
								<div>
									<h4 class="font-medium text-white">{mistakeWithCategory.category.name}</h4>
									{#if mistakeWithCategory.mistake.description}
										<p class="text-gray-300 text-sm mt-1">{mistakeWithCategory.mistake.description}</p>
									{/if}
									{#if mistakeWithCategory.mistake.impact_amount}
										<p class="text-red-400 text-sm mt-1">
											Impact: {formatCurrency(mistakeWithCategory.mistake.impact_amount)}
										</p>
									{/if}
								</div>
								<span class="px-2 py-1 rounded text-xs text-white" style="background-color: {getSeverityColor(mistakeWithCategory.category.severity)}">
									{mistakeWithCategory.category.severity}
								</span>
							</div>
						</div>
					{/each}
				</div>
			</div>
		{/if}

		<!-- Tags -->
		{#if tradeDetails.tags.length > 0}
			<div class="bg-gray-800 p-6 rounded-lg">
				<h3 class="text-lg font-semibold text-white mb-4">Tags</h3>
				<div class="flex flex-wrap gap-2">
					{#each tradeDetails.tags as tag}
						<span class="px-3 py-1 rounded-full text-sm bg-blue-600 text-white">
							{tag.name}
						</span>
					{/each}
				</div>
			</div>
		{/if}
	{:else}
		<div class="text-center py-12">
			<h3 class="text-lg font-medium text-gray-300 mb-2">Trade not found</h3>
			<p class="text-gray-400">The trade you're looking for doesn't exist or has been deleted.</p>
		</div>
	{/if}
</div>