<script lang="ts">
	import { createEventDispatcher } from 'svelte';

	export let isOpen = false;

	const dispatch = createEventDispatcher();

	interface FilterCriteria {
		symbol: string;
		market_type: string;
		direction: string;
		status: string;
		date_from: string;
		date_to: string;
		pnl_min: number | null;
		pnl_max: number | null;
		strategy_id: number | null;
		has_mistakes: boolean | null;
		notes_contains: string;
	}

	let filters: FilterCriteria = {
		symbol: '',
		market_type: 'all',
		direction: 'all',
		status: 'all',
		date_from: '',
		date_to: '',
		pnl_min: null,
		pnl_max: null,
		strategy_id: null,
		has_mistakes: null,
		notes_contains: ''
	};

	// Saved filters
	let savedFilters: { name: string; filters: FilterCriteria }[] = [
		{
			name: 'Losing Trades',
			filters: {
				...filters,
				status: 'closed',
				pnl_max: -0.01
			}
		},
		{
			name: 'This Month',
			filters: {
				...filters,
				date_from: new Date(new Date().getFullYear(), new Date().getMonth(), 1).toISOString().split('T')[0],
				date_to: new Date().toISOString().split('T')[0]
			}
		},
		{
			name: 'Big Winners (>$1000)',
			filters: {
				...filters,
				status: 'closed',
				pnl_min: 1000
			}
		},
		{
			name: 'Trades with Mistakes',
			filters: {
				...filters,
				has_mistakes: true
			}
		}
	];

	function applyFilters() {
		dispatch('filtersChanged', filters);
		isOpen = false;
	}

	function clearFilters() {
		filters = {
			symbol: '',
			market_type: 'all',
			direction: 'all',
			status: 'all',
			date_from: '',
			date_to: '',
			pnl_min: null,
			pnl_max: null,
			strategy_id: null,
			has_mistakes: null,
			notes_contains: ''
		};
	}

	function applySavedFilter(savedFilter: any) {
		filters = { ...savedFilter.filters };
		applyFilters();
	}

	function saveCurrentFilter() {
		const name = prompt('Enter a name for this filter:');
		if (name) {
			savedFilters = [...savedFilters, { name, filters: { ...filters } }];
		}
	}

	function close() {
		isOpen = false;
	}
</script>

{#if isOpen}
	<div class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4">
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<h2 class="text-xl font-semibold text-white">Advanced Search & Filters</h2>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close Advanced Filter"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<!-- Content -->
			<div class="p-6 overflow-y-auto max-h-[70vh]">
				<!-- Quick Filters -->
				<div class="mb-6">
					<h3 class="text-lg font-medium text-white mb-3">Quick Filters</h3>
					<div class="grid grid-cols-2 md:grid-cols-4 gap-2">
						{#each savedFilters as savedFilter}
							<button
								on:click={() => applySavedFilter(savedFilter)}
								class="text-left p-3 bg-gray-700 hover:bg-gray-600 rounded transition-colors"
							>
								<div class="font-medium text-white text-sm">{savedFilter.name}</div>
							</button>
						{/each}
					</div>
				</div>

				<!-- Custom Filters -->
				<div class="space-y-6">
					<h3 class="text-lg font-medium text-white">Custom Filters</h3>

					<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
						<!-- Symbol -->
						<div>
							<label for="symbol" class="block text-sm font-medium text-gray-300 mb-2">
								Symbol
							</label>
							<input
								id="symbol"
								type="text"
								bind:value={filters.symbol}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="e.g., AAPL, TSLA"
							/>
						</div>

						<!-- Market Type -->
						<div>
							<label for="market_type" class="block text-sm font-medium text-gray-300 mb-2">
								Market Type
							</label>
							<select
								id="market_type"
								bind:value={filters.market_type}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							>
								<option value="all">All Markets</option>
								<option value="traditional">📈 Traditional</option>
								<option value="prediction">🔮 Prediction</option>
							</select>
						</div>

						<!-- Direction -->
						<div>
							<label for="direction" class="block text-sm font-medium text-gray-300 mb-2">
								Direction
							</label>
							<select
								id="direction"
								bind:value={filters.direction}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							>
								<option value="all">All Directions</option>
								<option value="long">📈 Long</option>
								<option value="short">📉 Short</option>
								<option value="yes">✅ Yes</option>
								<option value="no">❌ No</option>
							</select>
						</div>

						<!-- Status -->
						<div>
							<label for="status" class="block text-sm font-medium text-gray-300 mb-2">
								Status
							</label>
							<select
								id="status"
								bind:value={filters.status}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							>
								<option value="all">All Statuses</option>
								<option value="open">Open</option>
								<option value="closed">Closed</option>
							</select>
						</div>

						<!-- Date From -->
						<div>
							<label for="date_from" class="block text-sm font-medium text-gray-300 mb-2">
								Date From
							</label>
							<input
								id="date_from"
								type="date"
								bind:value={filters.date_from}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							/>
						</div>

						<!-- Date To -->
						<div>
							<label for="date_to" class="block text-sm font-medium text-gray-300 mb-2">
								Date To
							</label>
							<input
								id="date_to"
								type="date"
								bind:value={filters.date_to}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							/>
						</div>

						<!-- P&L Min -->
						<div>
							<label for="pnl_min" class="block text-sm font-medium text-gray-300 mb-2">
								Min P&L ($)
							</label>
							<input
								id="pnl_min"
								type="number"
								step="0.01"
								bind:value={filters.pnl_min}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="e.g., -500"
							/>
						</div>

						<!-- P&L Max -->
						<div>
							<label for="pnl_max" class="block text-sm font-medium text-gray-300 mb-2">
								Max P&L ($)
							</label>
							<input
								id="pnl_max"
								type="number"
								step="0.01"
								bind:value={filters.pnl_max}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
								placeholder="e.g., 1000"
							/>
						</div>

						<!-- Has Mistakes -->
						<div>
							<label for="has_mistakes" class="block text-sm font-medium text-gray-300 mb-2">
								Mistakes
							</label>
							<select
								id="has_mistakes"
								bind:value={filters.has_mistakes}
								class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							>
								<option value={null}>All Trades</option>
								<option value={true}>With Mistakes</option>
								<option value={false}>No Mistakes</option>
							</select>
						</div>
					</div>

					<!-- Notes Search -->
					<div>
						<label for="notes_contains" class="block text-sm font-medium text-gray-300 mb-2">
							Notes Contains
						</label>
						<input
							id="notes_contains"
							type="text"
							bind:value={filters.notes_contains}
							class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
							placeholder="Search in trade notes..."
						/>
					</div>
				</div>

				<!-- Action Buttons -->
				<div class="flex gap-3 mt-8 pt-6 border-t border-gray-700">
					<button
						on:click={applyFilters}
						class="bg-blue-600 hover:bg-blue-700 px-6 py-2 rounded font-medium transition-colors"
					>
						Apply Filters
					</button>
					<button
						on:click={clearFilters}
						class="bg-gray-600 hover:bg-gray-700 px-6 py-2 rounded font-medium transition-colors"
					>
						Clear All
					</button>
					<button
						on:click={saveCurrentFilter}
						class="bg-green-600 hover:bg-green-700 px-6 py-2 rounded font-medium transition-colors"
					>
						Save Filter
					</button>
				</div>
			</div>
		</div>
	</div>
{/if}