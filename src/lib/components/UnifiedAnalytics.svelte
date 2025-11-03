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
	let dbInitialized = false;

	onMount(async () => {
		// Ensure database is initialized first
		try {
			await invoke('init_database');
			dbInitialized = true;
			if (isExpanded) {
				await loadCharts(); // Load charts first
				await loadAnalyticsData();
			}
		} catch (error) {
			console.error('Failed to initialize database:', error);
		}
	});

	$: {
		if (isExpanded && typeof window !== 'undefined' && dbInitialized) {
			loadCharts().then(() => {
				loadAnalyticsData();
			});
		}
	}

	async function loadAnalyticsData() {
		if (typeof window === 'undefined' || !isExpanded || !dbInitialized) return;
		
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
					borderColor: '#FF6600',
					backgroundColor: 'rgba(255, 102, 0, 0.1)',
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
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						}
					}
				},
				scales: {
					x: {
						ticks: {
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						},
						grid: {
							color: '#404040'
						}
					},
					y: {
						ticks: {
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						},
						grid: {
							color: '#404040'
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
						'#FF0000', '#FF0000', '#FF6600', '#FFBF00',
						'#FFBF00', '#00FF00', '#00FF00', '#FF6600',
						'#FF6600', '#00FF00'
					],
					borderColor: '#404040',
					borderWidth: 1
				}]
			},
			options: {
				responsive: true,
				maintainAspectRatio: false,
				plugins: {
					legend: {
						labels: {
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						}
					}
				},
				scales: {
					x: {
						ticks: {
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						},
						grid: {
							color: '#404040'
						}
					},
					y: {
						ticks: {
							color: '#CCCCCC',
							font: {
								family: 'Consolas, Monaco, Courier New, monospace'
							}
						},
						grid: {
							color: '#404040'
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

<div class="bg-terminal-dark terminal-border mb-8">
	<!-- Header -->
	<div class="flex justify-between items-center p-6 border-b border-terminal-border">
		<div>
			<h2 class="text-2xl font-bold text-terminal-text font-terminal">Analytics Dashboard</h2>
			<p class="text-terminal-muted text-sm font-terminal">Performance metrics and insights</p>
		</div>
		<button
			on:click={toggleExpanded}
			class="flex items-center gap-2 text-terminal-muted hover:text-primary transition-colors font-terminal"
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
					<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-primary"></div>
				</div>
			{:else}
				<!-- KPI Tiles -->
				{#if metrics}
					<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
						<!-- Total P&L -->
						<div class="bg-terminal-black terminal-border p-4">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-terminal-muted font-terminal">Net P&L</p>
									<p class="text-xl font-bold font-terminal {metrics.netPnl >= 0 ? 'text-success' : 'text-danger'}">
										{formatCurrency(metrics.netPnl)}
									</p>
								</div>
								<div class="text-xl">{metrics.netPnl >= 0 ? '📈' : '📉'}</div>
							</div>
						</div>

						<!-- Win Rate -->
						<div class="bg-terminal-black terminal-border p-4">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-terminal-muted font-terminal">Win Rate</p>
									<p class="text-xl font-bold text-primary font-terminal">
										{formatPercentage(metrics.winRate)}
									</p>
								</div>
								<div class="text-xl">🎯</div>
							</div>
						</div>

						<!-- Expectancy -->
						<div class="bg-terminal-black terminal-border p-4">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-terminal-muted font-terminal">Expectancy</p>
									<p class="text-xl font-bold font-terminal {metrics.expectancy >= 0 ? 'text-success' : 'text-danger'}">
										{formatCurrency(metrics.expectancy)}
									</p>
								</div>
								<div class="text-xl">💡</div>
							</div>
						</div>

						<!-- Total Trades -->
						<div class="bg-terminal-black terminal-border p-4">
							<div class="flex items-center justify-between">
								<div>
									<p class="text-sm font-medium text-terminal-muted font-terminal">Total Trades</p>
									<p class="text-xl font-bold text-terminal-text font-terminal">{metrics.totalTrades}</p>
								</div>
								<div class="text-xl">📊</div>
							</div>
						</div>
					</div>
				{/if}

				<!-- Charts Section -->
				<div class="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
					<!-- Profit Over Time Chart -->
					<div class="bg-terminal-black terminal-border p-4">
						<h3 class="text-lg font-semibold text-terminal-text font-terminal mb-4">Profit Over Time</h3>
						<div class="h-48">
							<canvas bind:this={equityChartCanvas}></canvas>
						</div>
					</div>

					<!-- Win/Loss Distribution Chart -->
					<div class="bg-terminal-black terminal-border p-4">
						<h3 class="text-lg font-semibold text-terminal-text font-terminal mb-4">Win/Loss Distribution</h3>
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
							<div class="bg-terminal-black terminal-border p-4">
								<h3 class="text-lg font-semibold text-terminal-text font-terminal mb-4">Performance by Asset Type</h3>
								<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
									{#each winLossBreakdown.byAssetType as assetData}
										<div class="bg-terminal-dark terminal-border p-3">
											<div class="flex items-center justify-between mb-2">
												<h4 class="font-medium text-terminal-text font-terminal capitalize">{assetData.assetType}</h4>
												<span class="text-xs text-terminal-muted font-terminal">{assetData.trades} trades</span>
											</div>
											<div class="space-y-1 text-xs font-terminal">
												<div class="flex justify-between">
													<span class="text-terminal-muted">Win Rate:</span>
													<span class="{assetData.winRate >= 0.5 ? 'text-success' : 'text-danger'}">
														{formatPercentage(assetData.winRate)}
													</span>
												</div>
												<div class="flex justify-between">
													<span class="text-terminal-muted">Net P&L:</span>
													<span class="{assetData.netPnl >= 0 ? 'text-success' : 'text-danger'}">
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
						<div class="bg-terminal-black terminal-border p-4">
							<h3 class="text-lg font-semibold text-terminal-text font-terminal mb-4">Trading Streaks</h3>
							<div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
								<div class="text-center">
									<p class="text-xs text-terminal-muted font-terminal">Max Win Streak</p>
									<p class="text-2xl font-bold text-success font-terminal">{winLossBreakdown.winningStreaks.maxStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-terminal-muted font-terminal">Current Win Streak</p>
									<p class="text-2xl font-bold text-success font-terminal">{winLossBreakdown.winningStreaks.currentStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-terminal-muted font-terminal">Max Loss Streak</p>
									<p class="text-2xl font-bold text-danger font-terminal">{winLossBreakdown.losingStreaks.maxStreak}</p>
								</div>
								<div class="text-center">
									<p class="text-xs text-terminal-muted font-terminal">Current Loss Streak</p>
									<p class="text-2xl font-bold text-danger font-terminal">{winLossBreakdown.losingStreaks.currentStreak}</p>
								</div>
							</div>
						</div>
					</div>
				{/if}
			{/if}
		</div>
	{/if}
</div>