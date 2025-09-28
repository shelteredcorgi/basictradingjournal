<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { onMount } from 'svelte';

	export let isOpen = false;

	interface FeeTemplate {
		id: number;
		name: string;
		asset_type: string;
		venue: string;
		fee_structure: string;
		minimum_fee: number | null;
		maximum_fee: number | null;
		created_at: string;
		updated_at: string;
	}

	let templates: any[] = [];
	let loading = false;
	let showCreateForm = false;
	let editingTemplate: any = null;

	// Form data
	let formData = {
		name: '',
		asset_type: 'stock',
		venue: '',
		fee_type: 'per_share',
		rate: 0,
		minimum: null as number | null,
		maximum: null as number | null
	};

	const assetTypes = [
		{ value: 'stock', label: '📈 Stocks' },
		{ value: 'option', label: '📊 Options' },
		{ value: 'crypto', label: '₿ Cryptocurrency' },
		{ value: 'forex', label: '💱 Forex' },
		{ value: 'future', label: '📅 Futures' },
		{ value: 'prediction', label: '🔮 Prediction Markets' }
	];

	const feeTypes = [
		{ value: 'per_share', label: 'Per Share', description: '$0.005 per share' },
		{ value: 'per_trade', label: 'Per Trade', description: '$4.95 per trade' },
		{ value: 'percentage', label: 'Percentage', description: '0.1% of trade value' },
		{ value: 'tiered', label: 'Tiered', description: 'Volume-based tiers' },
		{ value: 'spread', label: 'Spread', description: 'Bid-ask spread' }
	];

	const commonVenues = [
		'Interactive Brokers', 'TD Ameritrade', 'Charles Schwab', 'E*TRADE', 'Fidelity',
		'Robinhood', 'Webull', 'Coinbase', 'Binance', 'Kraken', 'Polymarket', 'Kalshi'
	];

	const presetTemplates = [
		{
			name: 'Interactive Brokers - US Stocks',
			asset_type: 'stock',
			venue: 'Interactive Brokers',
			fee_type: 'per_share',
			rate: 0.005,
			minimum: 1.00,
			maximum: null
		},
		{
			name: 'TD Ameritrade - Stock Trading',
			asset_type: 'stock',
			venue: 'TD Ameritrade',
			fee_type: 'per_trade',
			rate: 0,
			minimum: null,
			maximum: null
		},
		{
			name: 'Schwab - Online Equity',
			asset_type: 'stock',
			venue: 'Charles Schwab',
			fee_type: 'per_trade',
			rate: 0,
			minimum: null,
			maximum: null
		},
		{
			name: 'E*TRADE - Stock Commission',
			asset_type: 'stock',
			venue: 'E*TRADE',
			fee_type: 'per_trade',
			rate: 0,
			minimum: null,
			maximum: null
		},
		{
			name: 'Coinbase Pro - Maker Fee',
			asset_type: 'crypto',
			venue: 'Coinbase',
			fee_type: 'percentage',
			rate: 0.5,
			minimum: null,
			maximum: null
		},
		{
			name: 'Polymarket - Trading Fee',
			asset_type: 'prediction',
			venue: 'Polymarket',
			fee_type: 'percentage',
			rate: 2.0,
			minimum: null,
			maximum: null
		}
	];

	onMount(() => {
		if (isOpen) {
			loadTemplates();
		}
	});

	async function loadTemplates() {
		loading = true;
		try {
			templates = await invoke<any[]>('get_fee_templates', {
				assetType: null,
				venue: null
			});
		} catch (error) {
			console.error('Failed to load fee templates:', error);
		} finally {
			loading = false;
		}
	}

	function resetForm() {
		formData = {
			name: '',
			asset_type: 'stock',
			venue: '',
			fee_type: 'per_share',
			rate: 0,
			minimum: null,
			maximum: null
		};
		editingTemplate = null;
		showCreateForm = false;
	}

	function applyPreset(preset: any) {
		formData = { ...preset };
		showCreateForm = true;
	}

	async function saveTemplate() {
		try {
			await invoke('create_fee_template', {
				name: formData.name,
				assetType: formData.asset_type,
				venue: formData.venue,
				feeType: formData.fee_type,
				rate: formData.rate,
				minimum: formData.minimum,
				maximum: formData.maximum
			});

			resetForm();
			loadTemplates();
		} catch (error) {
			console.error('Failed to save template:', error);
			alert('Failed to save template: ' + error);
		}
	}

	function calculateEstimate(quantity: number, price: number) {
		const template = formData;
		let fee = 0;

		switch (template.fee_type) {
			case 'per_share':
				fee = quantity * template.rate;
				break;
			case 'per_trade':
				fee = template.rate;
				break;
			case 'percentage':
				fee = (quantity * price * template.rate) / 100;
				break;
			default:
				fee = 0;
		}

		if (template.minimum && fee < template.minimum) fee = template.minimum;
		if (template.maximum && fee > template.maximum) fee = template.maximum;

		return fee;
	}

	function getFeeTypeDisplay(feeType: string, rate: number): string {
		switch (feeType) {
			case 'per_share':
				return `$${rate.toFixed(3)} per share`;
			case 'per_trade':
				return rate === 0 ? 'Free' : `$${rate.toFixed(2)} per trade`;
			case 'percentage':
				return `${rate}% of trade value`;
			case 'tiered':
				return 'Volume-based tiers';
			case 'spread':
				return 'Bid-ask spread';
			default:
				return 'Custom';
		}
	}

	function close() {
		isOpen = false;
		resetForm();
	}

	$: if (isOpen) {
		loadTemplates();
	}
</script>

{#if isOpen}
	<div class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4">
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-6xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<h2 class="text-xl font-semibold text-white">Fee & Commission Templates</h2>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close Fee Template Manager"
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
					<!-- Create New Button and Quick Presets -->
					<div class="flex justify-between items-center mb-6">
						<h3 class="text-lg font-medium text-white">
							{templates.length} {templates.length === 1 ? 'Template' : 'Templates'}
						</h3>
						<button
							on:click={() => showCreateForm = true}
							class="bg-green-600 hover:bg-green-700 px-4 py-2 rounded font-medium transition-colors flex items-center gap-2"
						>
							<span>+</span>
							New Template
						</button>
					</div>

					<!-- Popular Presets -->
					{#if !showCreateForm && templates.length === 0}
						<div class="bg-gray-700 p-6 rounded-lg mb-6">
							<h4 class="text-lg font-medium text-white mb-4">🚀 Quick Start Presets</h4>
							<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
								{#each presetTemplates as preset}
									<button
										on:click={() => applyPreset(preset)}
										class="text-left p-3 bg-gray-600 hover:bg-gray-500 rounded transition-colors"
									>
										<div class="font-medium text-white">{preset.name}</div>
										<div class="text-sm text-gray-300">
											{getFeeTypeDisplay(preset.fee_type, preset.rate)}
										</div>
									</button>
								{/each}
							</div>
						</div>
					{/if}

					<!-- Create/Edit Form -->
					{#if showCreateForm}
						<div class="bg-gray-700 p-6 rounded-lg mb-6">
							<h4 class="text-lg font-medium text-white mb-4">
								{editingTemplate ? 'Edit Template' : 'Create New Fee Template'}
							</h4>

							<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
								<!-- Template Name -->
								<div class="md:col-span-2">
									<label for="name" class="block text-sm font-medium text-gray-300 mb-2">
										Template Name *
									</label>
									<input
										id="name"
										type="text"
										bind:value={formData.name}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
										placeholder="e.g., Interactive Brokers - US Stocks"
										required
									/>
								</div>

								<!-- Asset Type -->
								<div>
									<label for="asset_type" class="block text-sm font-medium text-gray-300 mb-2">
										Asset Type *
									</label>
									<select
										id="asset_type"
										bind:value={formData.asset_type}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
									>
										{#each assetTypes as type}
											<option value={type.value}>{type.label}</option>
										{/each}
									</select>
								</div>

								<!-- Venue -->
								<div>
									<label for="venue" class="block text-sm font-medium text-gray-300 mb-2">
										Broker/Exchange *
									</label>
									<input
										id="venue"
										type="text"
										bind:value={formData.venue}
										list="venues"
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
										placeholder="e.g., Interactive Brokers"
										required
									/>
									<datalist id="venues">
										{#each commonVenues as venue}
											<option value={venue}>{venue}</option>
										{/each}
									</datalist>
								</div>

								<!-- Fee Type -->
								<div>
									<label for="fee_type" class="block text-sm font-medium text-gray-300 mb-2">
										Fee Structure *
									</label>
									<select
										id="fee_type"
										bind:value={formData.fee_type}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
									>
										{#each feeTypes as type}
											<option value={type.value}>{type.label}</option>
										{/each}
									</select>
									<p class="text-xs text-gray-400 mt-1">
										{feeTypes.find(t => t.value === formData.fee_type)?.description || ''}
									</p>
								</div>

								<!-- Rate -->
								<div>
									<label for="rate" class="block text-sm font-medium text-gray-300 mb-2">
										{formData.fee_type === 'percentage' ? 'Rate (%)' :
										 formData.fee_type === 'per_share' ? 'Rate ($ per share)' :
										 'Rate ($)'}
									</label>
									<input
										id="rate"
										type="number"
										step="0.001"
										bind:value={formData.rate}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
										placeholder="0.005"
									/>
								</div>

								<!-- Minimum Fee -->
								<div>
									<label for="minimum" class="block text-sm font-medium text-gray-300 mb-2">
										Minimum Fee ($)
									</label>
									<input
										id="minimum"
										type="number"
										step="0.01"
										bind:value={formData.minimum}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
										placeholder="1.00"
									/>
								</div>

								<!-- Maximum Fee -->
								<div>
									<label for="maximum" class="block text-sm font-medium text-gray-300 mb-2">
										Maximum Fee ($)
									</label>
									<input
										id="maximum"
										type="number"
										step="0.01"
										bind:value={formData.maximum}
										class="w-full px-3 py-2 border border-gray-600 rounded-md bg-gray-800 text-white focus:outline-none focus:ring-2 focus:ring-green-500"
										placeholder="100.00"
									/>
								</div>
							</div>

							<!-- Fee Calculator Preview -->
							<div class="mt-6 p-4 bg-gray-600 rounded-lg">
								<h5 class="text-white font-medium mb-3">Fee Calculator Preview</h5>
								<div class="grid grid-cols-3 gap-4 text-center">
									<div>
										<div class="text-sm text-gray-300">100 shares @ $50</div>
										<div class="text-lg font-bold text-green-400">
											${calculateEstimate(100, 50).toFixed(2)}
										</div>
									</div>
									<div>
										<div class="text-sm text-gray-300">500 shares @ $25</div>
										<div class="text-lg font-bold text-green-400">
											${calculateEstimate(500, 25).toFixed(2)}
										</div>
									</div>
									<div>
										<div class="text-sm text-gray-300">1000 shares @ $10</div>
										<div class="text-lg font-bold text-green-400">
											${calculateEstimate(1000, 10).toFixed(2)}
										</div>
									</div>
								</div>
							</div>

							<!-- Form Actions -->
							<div class="flex gap-3 mt-6">
								<button
									on:click={saveTemplate}
									disabled={!formData.name.trim() || !formData.venue.trim()}
									class="bg-green-600 hover:bg-green-700 disabled:bg-gray-600 px-4 py-2 rounded font-medium transition-colors"
								>
									{editingTemplate ? 'Update' : 'Create'} Template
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

					<!-- Templates List -->
					{#if templates.length === 0 && !showCreateForm}
						<div class="text-center py-12">
							<div class="text-gray-400 mb-4">
								<svg class="w-16 h-16 mx-auto mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
									<path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1" />
								</svg>
							</div>
							<h3 class="text-lg font-medium text-gray-300 mb-2">No fee templates yet</h3>
							<p class="text-gray-400 mb-4">Create templates to automatically calculate trading fees and commissions</p>
						</div>
					{:else if !showCreateForm}
						<div class="grid gap-4">
							{#each templates as template}
								<div class="bg-gray-700 p-4 rounded-lg">
									<div class="flex items-start justify-between">
										<div class="flex-1">
											<div class="flex items-center gap-3 mb-2">
												<h4 class="text-lg font-medium text-white">{template[1]}</h4>
												<span class="px-2 py-1 rounded text-xs bg-gray-600">
													{template[2]} • {template[3]}
												</span>
											</div>

											<div class="text-green-400 font-medium mb-2">
												{getFeeTypeDisplay(template[4], template[5])}
											</div>

											<div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
												{#if template[6] !== null}
													<div>
														<span class="text-gray-400">Minimum:</span>
														<span class="text-white ml-1">${template[6].toFixed(2)}</span>
													</div>
												{/if}
												{#if template[7] !== null}
													<div>
														<span class="text-gray-400">Maximum:</span>
														<span class="text-white ml-1">${template[7].toFixed(2)}</span>
													</div>
												{/if}
											</div>
										</div>
									</div>
								</div>
							{/each}
						</div>
					{/if}

					<!-- Info Section -->
					<div class="mt-8 p-4 bg-blue-900 bg-opacity-30 rounded-lg">
						<h4 class="text-sm font-medium text-blue-400 mb-2">💡 How Fee Templates Work</h4>
						<div class="text-sm text-gray-300 space-y-1">
							<div>• Templates automatically calculate fees when importing trades</div>
							<div>• Per-share fees multiply by quantity (e.g., $0.005 × 100 shares = $0.50)</div>
							<div>• Percentage fees are calculated on trade value (e.g., 0.1% × $5,000 = $5.00)</div>
							<div>• Minimum and maximum limits ensure fees stay within bounds</div>
						</div>
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}