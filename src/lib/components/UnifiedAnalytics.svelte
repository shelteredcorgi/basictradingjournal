<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount, onDestroy } from 'svelte';
	import { MetricsCalculator, type TradeWithLegs, type TradeMetrics, type PredictionMetrics, type WinLossBreakdown } from '$lib/utils/metrics';

	// Lazy load Chart.js only when expanded and charts are needed
	let ChartLib: any = null;
	let chartsLoaded = false;

	async function loadCharts() {
		if (chartsLoaded || ChartLib) return;
		
		try {
			const chartModule = await import('chart.js');
			ChartLib = chartModule.Chart;
			
			const {
				LineController,
				BarController,
				CategoryScale,
				LinearScale,
				PointElement,
				LineElement,
				BarElement,
				Title,
				Tooltip,
				Legend,
				Filler
			} = chartModule;

			// Only register the chart components we actually use
			ChartLib.register(
				LineController,
				BarController,
				CategoryScale,
				LinearScale,
				PointElement,
				LineElement,
				BarElement,
				Title,
				Tooltip,
				Legend,
				Filler
			);
			
			chartsLoaded = true;
		} catch (error) {
			console.error('Failed to load Chart.js:', error);
		}
	}

	export let marketTypeFilter: 'all' | 'traditional' | 'prediction' = 'all';
	export let isExpanded = true;

	let tradesWithLegs: TradeWithLegs[] = [];
	let metrics: TradeMetrics | null = null;
	let predictionMetrics: PredictionMetrics | null = null;
	let winLossBreakdown: WinLossBreakdown | null = null;
	let loading = true;

	// Chart variables
	let equityChartCanvas: HTMLCanvasElement;
	let rDistributionCanvas: HTMLCanvasElement;
	let equityChart: any | null = null;
	let rDistributionChart: any | null = null;
	let lastDataHash = '';

	onMount(async () => {
		if (isExpanded) {
			await loadCharts(); // Load charts first
			await loadAnalyticsData();
		}
	});

	$: {
		if (isExpanded && typeof window !== 'undefined') {
			loadCharts().then(() => {
				loadAnalyticsData();
			});
		}
	}

	async function loadAnalyticsData() {
		if (typeof window === 'undefined' || !isExpanded) return;
		
		// Ensure charts are loaded before processing data
		if (!chartsLoaded) {
			await loadCharts();
		}

		loading = true;
		try {
			// Load trades with legs
			const filter = marketTypeFilter === 'all' ? null : marketTypeFilter;
			tradesWithLegs = await invoke<TradeWithLegs[]>('get_trades_with_legs', {
				marketTypeFilter: filter
			});

			// Calculate metrics
			metrics = MetricsCalculator.calculateTradeMetrics(tradesWithLegs);

			// Calculate prediction metrics if we have prediction trades
			const allTrades = tradesWithLegs.map(t => t.trade);
			predictionMetrics = MetricsCalculator.calculatePredictionMetrics(allTrades);

			// Calculate win/loss breakdown
			winLossBreakdown = MetricsCalculator.calculateWinLossBreakdown(tradesWithLegs);

			// Update charts after a brief delay to ensure canvases are rendered
			setTimeout(() => {
				updateCharts();
			}, 100);
		} catch (error) {
			console.error('Failed to load analytics data:', error);
		} finally {
			loading = false;
		}
	}

	function updateCharts() {
		if (!metrics || !tradesWithLegs || !isExpanded) return;

		// Only update if data actually changed
		const currentDataHash = JSON.stringify({
			tradesCount: tradesWithLegs.length,
			netPnl: metrics.netPnl,
			winRate: metrics.winRate
		});

		if (currentDataHash === lastDataHash) return;
		lastDataHash = currentDataHash;

		// Update profit over time chart
		updateEquityChart();

		// Update win/loss distribution chart
		updateRDistributionChart();
	}

	function updateEquityChart() {
		if (!equityChartCanvas || !ChartLib) return;

		const equityCurve = MetricsCalculator.generateEquityCurve(tradesWithLegs);

		if (equityChart) {
			equityChart.destroy();
		}

		const ctx = equityChartCanvas.getContext('2d');
		if (!ctx) return;

		equityChart = new ChartLib(ctx, {
			type: 'line',
			data: {
				labels: equityCurve.map(point => point.date),
				datasets: [{
					label: 'Profit Over Time',
					data: equityCurve.map(point => point.equity),
					borderColor: '#3B82F6',
					backgroundColor: 'rgba(59, 130, 246, 0.1)',
					fill: true,
					tension: 0.2
				}]
			},
			options: {
				responsive: true,
				maintainAspectRatio: false,
				plugins: {
					legend: {
						labels: {
							color: '#9CA3AF'
						}
					}
				},
				scales: {
					x: {
						ticks: {
							color: '#9CA3AF'
						},
						grid: {
							color: '#374151'
						}
					},
					y: {
						ticks: {
							color: '#9CA3AF'
						},
						grid: {
							color: '#374151'
						}
					}
				}
			}
		});
	}

	function updateRDistributionChart() {
		if (!rDistributionCanvas || !ChartLib) return;

		const rDistribution = MetricsCalculator.generateRDistribution(tradesWithLegs);

		if (rDistributionChart) {
			rDistributionChart.destroy();
		}

		const ctx = rDistributionCanvas.getContext('2d');
		if (!ctx) return;

		rDistributionChart = new ChartLib(ctx, {
			type: 'bar',
			data: {
				labels: rDistribution.map(d => d.range),
				datasets: [{
					label: 'Number of Trades',
					data: rDistribution.map(d => d.count),
					backgroundColor: [
						'#EF4444', '#F97316', '#F59E0B', '#EAB308',
						'#84CC16', '#22C55E', '#10B981', '#06B6D4',
						'#3B82F6', '#6366F1'
					],
					borderColor: '#374151',
					borderWidth: 1
				}]
			},
			options: {
				responsive: true,
				maintainAspectRatio: false,
				plugins: {
					legend: {
						labels: {
							color: '#9CA3AF'
						}
					}
				},
				scales: {
					x: {
						ticks: {
							color: '#9CA3AF'
						},
						grid: {
							color: '#374151'
						}
					},
					y: {
						ticks: {
							color: '#9CA3AF'
						},
						grid: {
							color: '#374151'
						}
					}
				}
			}
		});
	}

	function formatCurrency(value: number): string {
		return new Intl.NumberFormat('en-US', {
			style: 'currency',
			currency: 'USD',
			minimumFractionDigits: 2,
			maximumFractionDigits: 2,
		}).format(value);
	}

	function formatPercentage(value: number): string {
		return new Intl.NumberFormat('en-US', {
			style: 'percent',
			minimumFractionDigits: 1,
			maximumFractionDigits: 1,
		}).format(value);
	}

	function toggleExpanded() {
		isExpanded = !isExpanded;
		if (isExpanded && !metrics) {
			loadAnalyticsData();
		}
	}

	// Proper cleanup to prevent memory leaks
	onDestroy(() => {
		if (equityChart) {
			equityChart.destroy();
			equityChart = null;
		}
		if (rDistributionChart) {
			rDistributionChart.destroy();
			rDistributionChart = null;
		}
	});
</script>

<div class="bg-gray-800 rounded-lg mb-8">
	<!-- Header -->
	<div class="flex justify-between items-center p-6 border-b border-gray-700">
		<div>
			<h2 class="text-2xl font-bold text-white">Analytics Dashboard</h2>
			<p class="text-gray-400 text-sm">Performance metrics and insights</p>
		</div>
		<button
			on:click={toggleExpanded}
			class="flex items-center gap-2 text-gray-300 hover:text-white transition-colors"
		>
			{isExpanded ? 'Collapse' : 'Expand'}
			<svg
				class="w-4 h-4 transition-transform {isExpanded ? 'rotate-180' : ''}"
				fill="none"
				stroke="currentColor"
				viewBox="0 0 24 24"
			>
				<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7"></path>
			</svg>
		</button>
	</div>

	{#if isExpanded}
		<div class="p-6">
			{#if loading}
				<div class="flex items-center justify-center py-12">
					<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-400"></div>
				</div>
			{:else}
				<!-- KPI Tiles -->
				{#if metrics}
					<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
						<!-- Total P&L -->
						<div class="bg-gray-700 p-4 rounded-lg">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-gray-400">Net P&L</p>
									<p class="text-xl font-bold {metrics.netPnl >= 0 ? 'text-green-400' : 'text-red-400'}">
										{formatCurrency(metrics.netPnl)}
									</p>
								</div>
								<div class="text-xl">{metrics.netPnl >= 0 ? '📈' : '📉'}</div>
							</div>
						</div>

						<!-- Win Rate -->
						<div class="bg-gray-700 p-4 rounded-lg">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-gray-400">Win Rate</p>
									<p class="text-xl font-bold text-blue-400">
										{formatPercentage(metrics.winRate)}
									</p>
								</div>
								<div class="text-xl">🎯</div>
							</div>
						</div>

						<!-- Expectancy -->
						<div class="bg-gray-700 p-4 rounded-lg">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-gray-400">Expectancy</p>
									<p class="text-xl font-bold {metrics.expectancy >= 0 ? 'text-green-400' : 'text-red-400'}">
										{formatCurrency(metrics.expectancy)}
									</p>
								</div>
								<div class="text-xl">💡</div>
							</div>
						</div>

						<!-- Total Trades -->
						<div class="bg-gray-700 p-4 rounded-lg">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-gray-400">Total Trades</p>
									<p class="text-xl font-bold text-white">{metrics.totalTrades}</p>
								</div>
								<div class="text-xl">📊</div>
							</div>
						</div>
					</div>
				{/if}

				<!-- Charts Section -->
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
					<!-- Profit Over Time Chart -->
					<div class="bg-gray-700 p-4 rounded-lg">
						<h3 class="text-lg font-semibold text-white mb-4">Profit Over Time</h3>
						<div class="h-48">
							<canvas bind:this={equityChartCanvas}></canvas>
						</div>
					</div>

					<!-- Win/Loss Distribution Chart -->
					<div class="bg-gray-700 p-4 rounded-lg">
						<h3 class="text-lg font-semibold text-white mb-4">Win/Loss Distribution</h3>
						<div class="h-48">
							<canvas bind:this={rDistributionCanvas}></canvas>
						</div>
					</div>
				</div>

				<!-- Enhanced Win/Loss Breakdown -->
				{#if winLossBreakdown}
					<div class="space-y-6">
						<!-- Asset Type Performance -->
						{#if winLossBreakdown.byAssetType.length > 0}
							<div class="bg-gray-700 p-4 rounded-lg">
								<h3 class="text-lg font-semibold text-white mb-4">Performance by Asset Type</h3>
								<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
									{#each winLossBreakdown.byAssetType as assetData}
										<div class="bg-gray-600 p-3 rounded">
											<div class="flex items-center justify-between mb-2">
												<h4 class="font-medium text-white capitalize">{assetData.assetType}</h4>
												<span class="text-xs text-gray-400">{assetData.trades} trades</span>
											</div>
											<div class="space-y-1 text-xs">
												<div class="flex justify-between">
													<span class="text-gray-300">Win Rate:</span>
													<span class="{assetData.winRate >= 0.5 ? 'text-green-400' : 'text-red-400'}">
														{formatPercentage(assetData.winRate)}
													</span>
												</div>
												<div class="flex justify-between">
													<span class="text-gray-300">Net P&L:</span>
													<span class="{assetData.netPnl >= 0 ? 'text-green-400' : 'text-red-400'}">
														{formatCurrency(assetData.netPnl)}
													</span>
												</div>
											</div>
										</div>
									{/each}
								</div>
							</div>
						{/if}

						<!-- Trading Streaks -->
						<div class="bg-gray-700 p-4 rounded-lg">
							<h3 class="text-lg font-semibold text-white mb-4">Trading Streaks</h3>
							<div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
								<div class="text-center">
									<p class="text-xs text-gray-400">Max Win Streak</p>
									<p class="text-2xl font-bold text-green-400">{winLossBreakdown.winningStreaks.maxStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-gray-400">Current Win Streak</p>
									<p class="text-2xl font-bold text-green-400">{winLossBreakdown.winningStreaks.currentStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-gray-400">Max Loss Streak</p>
									<p class="text-2xl font-bold text-red-400">{winLossBreakdown.losingStreaks.maxStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-gray-400">Current Loss Streak</p>
									<p class="text-2xl font-bold text-red-400">{winLossBreakdown.losingStreaks.currentStreak}</p>
								</div>
							</div>
						</div>
					</div>
				{/if}
			{/if}
		</div>
	{/if}
</div>