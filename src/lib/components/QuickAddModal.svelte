<script lang="ts">
	import { createEventDispatcher } from 'svelte';
	import { invoke } from '@tauri-apps/api/tauri';

	const dispatch = createEventDispatcher();

	export let isOpen = false;

	let symbol = '';
	let venue = 'NYSE';
	let marketType: 'traditional' | 'prediction' = 'traditional';
	let direction: 'long' | 'short' | 'yes' | 'no' = 'long';
	let entryPrice = '';
	let quantity = '';
	let notes = '';
	let isSubmitting = false;

	// Prediction market specific fields
	let platform = 'polymarket';
	let question = '';

	$: {
		// Auto-adjust direction options based on market type
		if (marketType === 'prediction') {
			if (direction === 'long' || direction === 'short') {
				direction = 'yes';
			}
		} else {
			if (direction === 'yes' || direction === 'no') {
				direction = 'long';
			}
		}
	}

	const venues = [
		'NYSE', 'NASDAQ', 'TSX', 'LSE', 'BINANCE', 'COINBASE', 'KRAKEN',
		'POLYMARKET', 'KALSHI', 'MANIFOLD', 'METACULUS'
	];

	const platforms = [
		{ value: 'polymarket', label: 'Polymarket' },
		{ value: 'kalshi', label: 'Kalshi' },
		{ value: 'manifold', label: 'Manifold' },
		{ value: 'metaculus', label: 'Metaculus' },
		{ value: 'other', label: 'Other' }
	];

	function closeModal() {
		isOpen = false;
		dispatch('close');
		resetForm();
	}

	function resetForm() {
		symbol = '';
		venue = marketType === 'prediction' ? 'POLYMARKET' : 'NYSE';
		entryPrice = '';
		quantity = '';
		notes = '';
		question = '';
		platform = 'polymarket';
		isSubmitting = false;
	}

	async function handleSubmit() {
		if (!symbol.trim() || !entryPrice || !quantity) {
			return;
		}

		isSubmitting = true;

		try {
			// Create asset first
			const assetType = marketType === 'prediction' ? 'prediction' :
							 venue.includes('BINANCE') || venue.includes('COINBASE') || venue.includes('KRAKEN') ? 'crypto' : 'stock';

			const assetName = marketType === 'prediction' ? question : null;

			const assetId = await invoke<number>('create_asset', {
				symbol: symbol.trim(),
				venue,
				assetType,
				name: assetName
			});

			// Create trade
			const tradeId = await invoke<number>('create_trade', {
				assetId,
				openedAt: new Date().toISOString(),
				direction,
				marketType,
				notes: notes.trim() || null
			});

			// TODO: Create trade leg with entry price and quantity
			// TODO: Handle prediction market specific data

			dispatch('tradeCreated', { tradeId, symbol, marketType });
			closeModal();

		} catch (error) {
			console.error('Failed to create trade:', error);
			alert('Failed to create trade: ' + error);
		} finally {
			isSubmitting = false;
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			closeModal();
		} else if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
			handleSubmit();
		}
	}

	$: if (isOpen) {
		// Auto-adjust venue when switching market types
		if (marketType === 'prediction' && !['POLYMARKET', 'KALSHI', 'MANIFOLD', 'METACULUS'].includes(venue)) {
			venue = 'POLYMARKET';
		} else if (marketType === 'traditional' && ['POLYMARKET', 'KALSHI', 'MANIFOLD', 'METACULUS'].includes(venue)) {
			venue = 'NYSE';
		}
	}
</script>

{#if isOpen}
	<!-- Modal backdrop -->
	<div
		class="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50"
		on:click={closeModal}
		on:keydown={handleKeydown}
		role="button"
		tabindex="0"
	>
		<!-- Modal content -->
		<div
			class="bg-gray-800 rounded-lg p-6 w-full max-w-md mx-4 max-h-[90vh] overflow-y-auto"
			on:click|stopPropagation
			role="dialog"
			aria-labelledby="modal-title"
			tabindex="0"
		>
			<div class="flex justify-between items-center mb-6">
				<h2 id="modal-title" class="text-xl font-semibold text-white">Quick Add Trade</h2>
				<button
					on:click={closeModal}
					class="text-gray-400 hover:text-white text-2xl leading-none"
					aria-label="Close modal"
				>
					×
				</button>
			</div>

			<form on:submit|preventDefault={handleSubmit} class="space-y-4">
				<!-- Market Type Selector -->
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">
						Market Type
					</label>
					<div class="grid grid-cols-2 gap-2">
						<button
							type="button"
							class="px-4 py-2 rounded text-sm font-medium transition-colors {marketType === 'traditional'
								? 'bg-blue-600 text-white'
								: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
							on:click={() => marketType = 'traditional'}
						>
							📈 Traditional
						</button>
						<button
							type="button"
							class="px-4 py-2 rounded text-sm font-medium transition-colors {marketType === 'prediction'
								? 'bg-purple-600 text-white'
								: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
							on:click={() => marketType = 'prediction'}
						>
							🔮 Prediction
						</button>
					</div>
				</div>

				<!-- Symbol -->
				<div>
					<label for="symbol" class="block text-sm font-medium text-gray-300 mb-1">
						{marketType === 'prediction' ? 'Market Symbol/ID' : 'Symbol'}
					</label>
					<input
						id="symbol"
						type="text"
						bind:value={symbol}
						placeholder={marketType === 'prediction' ? 'e.g., TRUMP-2024, BTC-100K' : 'e.g., AAPL, TSLA, BTC'}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						required
					/>
				</div>

				{#if marketType === 'prediction'}
					<!-- Question for prediction markets -->
					<div>
						<label for="question" class="block text-sm font-medium text-gray-300 mb-1">
							Question/Description
						</label>
						<textarea
							id="question"
							bind:value={question}
							placeholder="e.g., Will Trump win the 2024 election?"
							rows="2"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500 resize-none"
						></textarea>
					</div>

					<!-- Platform -->
					<div>
						<label for="platform" class="block text-sm font-medium text-gray-300 mb-1">
							Platform
						</label>
						<select
							id="platform"
							bind:value={platform}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white focus:outline-none focus:border-blue-500"
						>
							{#each platforms as { value, label }}
								<option {value}>{label}</option>
							{/each}
						</select>
					</div>
				{/if}

				<!-- Venue -->
				<div>
					<label for="venue" class="block text-sm font-medium text-gray-300 mb-1">
						{marketType === 'prediction' ? 'Platform' : 'Exchange/Venue'}
					</label>
					<select
						id="venue"
						bind:value={venue}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white focus:outline-none focus:border-blue-500"
					>
						{#each venues as v}
							<option value={v}>{v}</option>
						{/each}
					</select>
				</div>

				<!-- Direction -->
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">
						Direction
					</label>
					<div class="grid grid-cols-2 gap-2">
						{#if marketType === 'traditional'}
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'long'
									? 'bg-green-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'long'}
							>
								📈 Long
							</button>
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'short'
									? 'bg-red-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'short'}
							>
								📉 Short
							</button>
						{:else}
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'yes'
									? 'bg-green-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'yes'}
							>
								✅ Yes
							</button>
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'no'
									? 'bg-red-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'no'}
							>
								❌ No
							</button>
						{/if}
					</div>
				</div>

				<div class="grid grid-cols-2 gap-4">
					<!-- Entry Price -->
					<div>
						<label for="entryPrice" class="block text-sm font-medium text-gray-300 mb-1">
							{marketType === 'prediction' ? 'Entry Odds' : 'Entry Price'}
						</label>
						<input
							id="entryPrice"
							type="number"
							step="0.01"
							bind:value={entryPrice}
							placeholder={marketType === 'prediction' ? '0.65' : '100.00'}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
							required
						/>
					</div>

					<!-- Quantity -->
					<div>
						<label for="quantity" class="block text-sm font-medium text-gray-300 mb-1">
							{marketType === 'prediction' ? 'Shares/Amount' : 'Quantity'}
						</label>
						<input
							id="quantity"
							type="number"
							step="0.01"
							bind:value={quantity}
							placeholder={marketType === 'prediction' ? '100' : '10'}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
							required
						/>
					</div>
				</div>

				<!-- Notes -->
				<div>
					<label for="notes" class="block text-sm font-medium text-gray-300 mb-1">
						Notes/Reason
					</label>
					<textarea
						id="notes"
						bind:value={notes}
						placeholder="Trade thesis, setup, or other notes..."
						rows="3"
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500 resize-none"
					></textarea>
				</div>

				<!-- Actions -->
				<div class="flex gap-3 pt-4">
					<button
						type="button"
						on:click={closeModal}
						class="flex-1 px-4 py-2 bg-gray-600 hover:bg-gray-500 text-white rounded font-medium transition-colors"
						disabled={isSubmitting}
					>
						Cancel
					</button>
					<button
						type="submit"
						class="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-800 disabled:opacity-50 text-white rounded font-medium transition-colors"
						disabled={isSubmitting || !symbol.trim() || !entryPrice || !quantity}
					>
						{#if isSubmitting}
							Adding...
						{:else}
							Add Trade
						{/if}
					</button>
				</div>

				<div class="text-xs text-gray-400 text-center pt-2">
					Press <kbd class="bg-gray-700 px-1 rounded">Esc</kbd> to close,
					<kbd class="bg-gray-700 px-1 rounded">Cmd+Enter</kbd> to submit
				</div>
			</form>
		</div>
	</div>
{/if}