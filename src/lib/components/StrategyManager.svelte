<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';

	export let isOpen = false;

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

	let strategies: Strategy[] = [];
	let loading = false;
	let showCreateForm = false;
	let editingStrategy: Strategy | null = null;

	// Form data
	let formData = {
		name: '',
		description: '',
		market_type: 'traditional',
		default_position_size: null as number | null,
		default_stop_loss: null as number | null,
		default_take_profit: null as number | null,
		tags: ''
	};

	onMount(() => {
		if (isOpen) {
			loadStrategies();
		}
	});

	async function loadStrategies() {
		loading = true;
		try {
			strategies = await invoke<Strategy[]>('get_strategies', {
				marketTypeFilter: null
			});
		} catch (error) {
			console.error('Failed to load strategies:', error);
		} finally {
			loading = false;
		}
	}

	function resetForm() {
		formData = {
			name: '',
			description: '',
			market_type: 'traditional',
			default_position_size: null,
			default_stop_loss: null,
			default_take_profit: null,
			tags: ''
		};
		editingStrategy = null;
		showCreateForm = false;
	}

	function startEdit(strategy: Strategy) {
		editingStrategy = strategy;
		formData = {
			name: strategy.name,
			description: strategy.description || '',
			market_type: strategy.market_type,
			default_position_size: strategy.default_position_size,
			default_stop_loss: strategy.default_stop_loss,
			default_take_profit: strategy.default_take_profit,
			tags: strategy.tags || ''
		};
		showCreateForm = true;
	}

	async function saveStrategy() {
		try {
			if (editingStrategy) {
				await invoke('update_strategy', {
					id: editingStrategy.id,
					name: formData.name,
					description: formData.description || null,
					marketType: formData.market_type,
					defaultPositionSize: formData.default_position_size,
					defaultStopLoss: formData.default_stop_loss,
					defaultTakeProfit: formData.default_take_profit,
					tags: formData.tags || null
				});
			} else {
				await invoke('create_strategy', {
					name: formData.name,
					description: formData.description || null,
					marketType: formData.market_type,
					defaultPositionSize: formData.default_position_size,
					defaultStopLoss: formData.default_stop_loss,
					defaultTakeProfit: formData.default_take_profit,
					tags: formData.tags || null
				});
			}

			resetForm();
			loadStrategies();
		} catch (error) {
			console.error('Failed to save strategy:', error);
			alert('Failed to save strategy: ' + error);
		}
	}

	async function deleteStrategy(id: number) {
		if (!confirm('Are you sure you want to delete this strategy?')) return;

		try {
			await invoke('delete_strategy', { id });
			loadStrategies();
		} catch (error) {
			console.error('Failed to delete strategy:', error);
			alert('Failed to delete strategy: ' + error);
		}
	}

	function close() {
		isOpen = false;
		resetForm();
	}

	$: if (isOpen) {
		loadStrategies();
	}
</script>

{#if isOpen}
	<!-- Modal Backdrop -->
	<div
		class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4"
		role="dialog"
		aria-modal="true"
		aria-labelledby="strategy-modal-title"
	>
		<!-- Modal Content -->
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<h2 id="strategy-modal-title" class="text-xl font-semibold text-white">
					Strategy Templates
				</h2>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<!-- Content -->
			<div class="p-6 overflow-y-auto max-h-[70vh]">
				{#if loading}
					<div class="flex items-center justify-center py-8">
						<div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-400"></div>
					</div>
				{:else}
					<!-- Create New Button -->
					<div class="flex justify-between items-center mb-6">
						<h3 class="text-lg font-medium text-white">
							{strategies.length} {strategies.length === 1 ? 'Strategy' : 'Strategies'}
						</h3>
						<button
							on:click={() => showCreateForm = true}
							class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors flex items-center gap-2"
						>
							<span>+</span>
							New Strategy
						</button>
					</div>

					<!-- Create/Edit Form -->
					{#if showCreateForm}
						<div class="bg-gray-700 p-6 rounded-lg mb-6">
							<h4 class="text-lg font-medium text-white mb-4">
								{editingStrategy ? 'Edit Strategy' : 'Create New Strategy'}
							</h4>

							<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
								<!-- Name -->
								<div>
									<label for="name" class="block text-sm font-medium text-gray-300 mb-2">
										Strategy Name *
									</label>
									<input
										id="name"
										type="text"
										bind:value={formData.name}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
										placeholder="e.g., Swing Trading"
										required
									/>
								</div>

								<!-- Market Type -->
								<div>
									<label for="market_type" class="block text-sm font-medium text-gray-300 mb-2">
										Market Type *
									</label>
									<select
										id="market_type"
										bind:value={formData.market_type}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
									>
										<option value="traditional">📈 Traditional</option>
										<option value="prediction">🔮 Prediction</option>
									</select>
								</div>

								<!-- Position Size -->
								<div>
									<label for="position_size" class="block text-sm font-medium text-gray-300 mb-2">
										Default Position Size
									</label>
									<input
										id="position_size"
										type="number"
										bind:value={formData.default_position_size}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
										placeholder="100"
										step="0.01"
									/>
								</div>

								<!-- Stop Loss -->
								<div>
									<label for="stop_loss" class="block text-sm font-medium text-gray-300 mb-2">
										Default Stop Loss (%)
									</label>
									<input
										id="stop_loss"
										type="number"
										bind:value={formData.default_stop_loss}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
										placeholder="5.0"
										step="0.1"
									/>
								</div>

								<!-- Take Profit -->
								<div>
									<label for="take_profit" class="block text-sm font-medium text-gray-300 mb-2">
										Default Take Profit (%)
									</label>
									<input
										id="take_profit"
										type="number"
										bind:value={formData.default_take_profit}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
										placeholder="10.0"
										step="0.1"
									/>
								</div>

								<!-- Tags -->
								<div>
									<label for="tags" class="block text-sm font-medium text-gray-300 mb-2">
										Tags
									</label>
									<input
										id="tags"
										type="text"
										bind:value={formData.tags}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
										placeholder="momentum, growth, tech"
									/>
								</div>
							</div>

							<!-- Description -->
							<div class="mt-4">
								<label for="description" class="block text-sm font-medium text-gray-300 mb-2">
									Description
								</label>
								<textarea
									id="description"
									bind:value={formData.description}
									rows="3"
									class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
									placeholder="Describe your strategy..."
								></textarea>
							</div>

							<!-- Form Actions -->
							<div class="flex gap-3 mt-6">
								<button
									on:click={saveStrategy}
									disabled={!formData.name.trim()}
									class="bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 px-4 py-2 rounded font-medium transition-colors"
								>
									{editingStrategy ? 'Update' : 'Create'} Strategy
								</button>
								<button
									on:click={resetForm}
									class="bg-gray-600 hover:bg-gray-700 px-4 py-2 rounded font-medium transition-colors"
								>
									Cancel
								</button>
							</div>
						</div>
					{/if}

					<!-- Strategies List -->
					{#if strategies.length === 0}
						<div class="text-center py-12">
							<div class="text-gray-400 mb-4">
								<svg class="w-16 h-16 mx-auto mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
									<path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M9 5H7a2 2 0 00-2 2v10a2 2 0 002 2h8a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" />
								</svg>
							</div>
							<h3 class="text-lg font-medium text-gray-300 mb-2">No strategies yet</h3>
							<p class="text-gray-400 mb-4">Create your first strategy template to get started</p>
							<button
								on:click={() => showCreateForm = true}
								class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded font-medium transition-colors"
							>
								Create Strategy
							</button>
						</div>
					{:else}
						<div class="grid gap-4">
							{#each strategies as strategy}
								<div class="bg-gray-700 p-4 rounded-lg">
									<div class="flex items-start justify-between">
										<div class="flex-1">
											<div class="flex items-center gap-3 mb-2">
												<h4 class="text-lg font-medium text-white">{strategy.name}</h4>
												<span class="px-2 py-1 rounded text-xs {strategy.market_type === 'prediction' ? 'bg-purple-600' : 'bg-blue-600'}">
													{strategy.market_type === 'prediction' ? '🔮 Prediction' : '📈 Traditional'}
												</span>
											</div>

											{#if strategy.description}
												<p class="text-gray-300 mb-3">{strategy.description}</p>
											{/if}

											<div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
												{#if strategy.default_position_size}
													<div>
														<span class="text-gray-400">Position Size:</span>
														<span class="text-white ml-1">{strategy.default_position_size}</span>
													</div>
												{/if}
												{#if strategy.default_stop_loss}
													<div>
														<span class="text-gray-400">Stop Loss:</span>
														<span class="text-red-400 ml-1">{strategy.default_stop_loss}%</span>
													</div>
												{/if}
												{#if strategy.default_take_profit}
													<div>
														<span class="text-gray-400">Take Profit:</span>
														<span class="text-green-400 ml-1">{strategy.default_take_profit}%</span>
													</div>
												{/if}
												{#if strategy.tags}
													<div>
														<span class="text-gray-400">Tags:</span>
														<span class="text-blue-400 ml-1">{strategy.tags}</span>
													</div>
												{/if}
											</div>
										</div>

										<div class="flex gap-2 ml-4">
											<button
												on:click={() => startEdit(strategy)}
												class="text-blue-400 hover:text-blue-300 transition-colors"
												aria-label="Edit strategy"
											>
												<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
													<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
												</svg>
											</button>
											<button
												on:click={() => deleteStrategy(strategy.id)}
												class="text-red-400 hover:text-red-300 transition-colors"
												aria-label="Delete strategy"
											>
												<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
													<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
												</svg>
											</button>
										</div>
									</div>
								</div>
							{/each}
						</div>
					{/if}
				{/if}
			</div>
		</div>
	</div>
{/if}