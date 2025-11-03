<script lang="ts">
	import { createEventDispatcher, onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/tauri';
	import { parseTradeInput, type ParsedTrade } from '$lib/utils/nlpParser';
	import { analyzeChartImage, type ChartAnalysisResult } from '$lib/utils/imageAnalysis';

	const dispatch = createEventDispatcher();

	onMount(async () => {
		// Ensure database is initialized when component mounts
		try {
			await invoke('init_database');
			dbInitialized = true;
		} catch (error) {
			console.error('Failed to initialize database:', error);
		}
	});

	// Also initialize when modal opens (in case it was closed and reopened)
	$: if (isOpen && !dbInitialized && typeof window !== 'undefined') {
		(async () => {
			try {
				await invoke('init_database');
				dbInitialized = true;
			} catch (error) {
				console.error('Failed to initialize database:', error);
			}
		})();
	}

	export let isOpen = false;
	export let enableNlp = true;

	// Input mode: 'form' or 'text'
	let inputMode: 'form' | 'text' = 'form';
	let textInput = '';
	let parsedPreview: ParsedTrade | null = null;
	let parseErrors: string[] = [];
	let isParsing = false;

	let symbol = '';
	let venue = 'NYSE';
	let assetType: 'stock' | 'crypto' | 'prediction' | 'defi' = 'stock';
	let direction: 'long' | 'short' | 'yes' | 'no' | 'stake' | 'unstake' = 'long';
	let entryPrice = '';
	let quantity = '';
	let notes = '';
	let leverage = '';
	let isSubmitting = false;
	let existingPosition = null;
	let showAddToPositionOption = false;
	let addToExistingPosition = false;

	// Prediction market specific fields
	let platform = 'polymarket';
	let question = '';

	// DeFi specific fields
	let protocol = '';
	let poolToken = '';
	let apy = '';

	// Image upload fields
	let uploadedImage: File | null = null;
	let imagePreview: string | null = null;
	let isDragOver = false;
	let imageAnalysisResult: ChartAnalysisResult | null = null;
	let isAnalyzingImage = false;
	let dbInitialized = false;


	const venuesByAssetType = {
		stock: ['NYSE', 'NASDAQ', 'TSX', 'LSE'],
		crypto: ['BINANCE', 'COINBASE', 'KRAKEN', 'UNISWAP'],
		prediction: ['POLYMARKET', 'KALSHI'],
		defi: ['ETHEREUM', 'POLYGON', 'ARBITRUM', 'OPTIMISM', 'BSC']
	};

	$: availableVenues = venuesByAssetType[assetType] || [];

	$: {
		// Auto-adjust direction options based on asset type
		if (assetType === 'prediction') {
			if (!['yes', 'no'].includes(direction)) {
				direction = 'yes';
			}
		} else if (assetType === 'defi') {
			if (!['stake', 'unstake'].includes(direction)) {
				direction = 'stake';
			}
		} else {
			if (!['long', 'short'].includes(direction)) {
				direction = 'long';
			}
		}

		// Auto-adjust venue based on asset type
		if (assetType === 'crypto') {
			venue = 'BINANCE';
		} else if (assetType === 'prediction') {
			venue = 'POLYMARKET';
		} else if (assetType === 'defi') {
			venue = 'ETHEREUM';
		} else {
			venue = 'NYSE';
		}
	}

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

	function getAssetName(): string | null {
		if (assetType === 'prediction') {
			return question.trim() || null;
		} else if (assetType === 'defi') {
			return protocol.trim() ? `${protocol} - ${poolToken || symbol}` : null;
		}
		return null;
	}

	async function checkForExistingPosition() {
		if (!symbol.trim()) {
			existingPosition = null;
			showAddToPositionOption = false;
			return;
		}

		try {
			// Create asset first to get asset ID
			const assetName = getAssetName();
			const assetId = await invoke<number>('create_asset', {
				symbol: symbol.trim(),
				venue,
				assetType,
				name: assetName
			});

			// Check for existing open position
			const position = await invoke<any>('find_open_position', {
				assetId,
				direction
			});

			if (position) {
				existingPosition = position;
				showAddToPositionOption = true;
			} else {
				existingPosition = null;
				showAddToPositionOption = false;
			}
		} catch (error) {
			console.log('No existing position found or error checking:', error);
			existingPosition = null;
			showAddToPositionOption = false;
		}
	}

	// Check for existing positions when symbol or direction changes
	$: if (symbol.trim() && direction) {
		checkForExistingPosition();
	}

	// Image handling functions
	async function handleImageUpload(file: File) {
		if (!file || !file.type.startsWith('image/')) {
			alert('Please select a valid image file (PNG, JPG, GIF, etc.)');
			return;
		}

		// Check file size (max 10MB)
		if (file.size > 10 * 1024 * 1024) {
			alert('Image file must be smaller than 10MB');
			return;
		}

		uploadedImage = file;

		// Create preview
		const reader = new FileReader();
		reader.onload = (e) => {
			imagePreview = e.target?.result as string;
		};
		reader.readAsDataURL(file);

		// Analyze image for green arrow and entry price
		isAnalyzingImage = true;
		imageAnalysisResult = null;

		try {
			const result = await analyzeChartImage(file);
			imageAnalysisResult = result;

			// If arrow found with good confidence and price extracted, auto-fill
			if (result.arrow.found && result.arrow.confidence > 0.5 && result.price.found && result.price.price) {
				if (!entryPrice || parseFloat(entryPrice) === 0) {
					entryPrice = result.price.price.toFixed(2);
				}
			}
		} catch (error) {
			console.error('Failed to analyze image:', error);
		} finally {
			isAnalyzingImage = false;
		}
	}

	function handleFileSelect(event: Event) {
		const input = event.target as HTMLInputElement;
		const file = input.files?.[0];
		if (file) {
			handleImageUpload(file);
		}
	}

	function handleDragOver(event: DragEvent) {
		event.preventDefault();
		isDragOver = true;
	}

	function handleDragLeave(event: DragEvent) {
		event.preventDefault();
		isDragOver = false;
	}

	function handleDrop(event: DragEvent) {
		event.preventDefault();
		isDragOver = false;

		const files = event.dataTransfer?.files;
		if (files && files.length > 0) {
			handleImageUpload(files[0]);
		}
	}

	function handlePaste(event: ClipboardEvent) {
		const items = event.clipboardData?.items;
		if (!items) return;

		for (let i = 0; i < items.length; i++) {
			const item = items[i];
			if (item.type.startsWith('image/')) {
				const file = item.getAsFile();
				if (file) {
					handleImageUpload(file);
					event.preventDefault();
				}
				break;
			}
		}
	}

	function removeImage() {
		uploadedImage = null;
		imagePreview = null;
		imageAnalysisResult = null;
		isAnalyzingImage = false;
	}

	function resetForm() {
		symbol = '';
		venue = 'NYSE';
		entryPrice = '';
		quantity = '';
		notes = '';
		leverage = '';
		existingPosition = null;
		showAddToPositionOption = false;
		addToExistingPosition = false;
		question = '';
		platform = 'polymarket';
		protocol = '';
		poolToken = '';
		apy = '';
		uploadedImage = null;
		imagePreview = null;
		isDragOver = false;
		isSubmitting = false;
		textInput = '';
		parsedPreview = null;
		parseErrors = [];
		inputMode = 'form';
	}

	// NLP parsing handler with debouncing
	let parseTimeout: ReturnType<typeof setTimeout> | null = null;

	function handleTextInput() {
		if (parseTimeout) {
			clearTimeout(parseTimeout);
		}

		if (!textInput.trim()) {
			parsedPreview = null;
			parseErrors = [];
			return;
		}

		isParsing = true;
		parseTimeout = setTimeout(() => {
			const result = parseTradeInput(textInput);
			parsedPreview = result.trade;
			parseErrors = result.errors;
			isParsing = false;

			// If parsing succeeded with good confidence, auto-fill form
			if (result.trade && result.trade.confidence > 0.6) {
				applyParsedToForm(result.trade);
			}
		}, 300); // 300ms debounce
	}

	function applyParsedToForm(parsed: ParsedTrade) {
		symbol = parsed.symbol;
		assetType = parsed.assetType;
		direction = parsed.direction;
		venue = parsed.venue;
		
		if (parsed.entryPrice) {
			entryPrice = parsed.entryPrice.toString();
		}
		
		if (parsed.quantity) {
			quantity = parsed.quantity.toString();
		}
		
		if (parsed.leverage) {
			leverage = parsed.leverage.toString();
		}
		
		if (parsed.notes) {
			notes = parsed.notes;
			
			// If prediction market, extract question
			if (assetType === 'prediction' && parsed.notes.length > 10) {
				question = parsed.notes;
			}
		}

		// Auto-check for existing positions
		if (symbol) {
			checkForExistingPosition();
		}
	}

	function useParsedTrade() {
		if (parsedPreview) {
			applyParsedToForm(parsedPreview);
			inputMode = 'form'; // Switch to form mode to review/edit
		}
	}

	function clearTextInput() {
		textInput = '';
		parsedPreview = null;
		parseErrors = [];
	}

	async function handleSubmit() {
		if (!symbol.trim() || !entryPrice || !quantity) {
			return;
		}

		// Ensure database is initialized before submitting
		if (!dbInitialized) {
			try {
				await invoke('init_database');
				dbInitialized = true;
			} catch (error) {
				console.error('Failed to initialize database:', error);
				alert('Database not initialized. Please try again.');
				return;
			}
		}

		isSubmitting = true;

		try {
			if (addToExistingPosition && existingPosition) {
				// Add to existing position
				await invoke('add_to_position', {
					tradeId: existingPosition.id,
					additionalQuantity: parseFloat(quantity),
					entryPrice: parseFloat(entryPrice)
				});

				// Create trade leg for the additional quantity
				await invoke('create_trade_leg', {
					tradeId: existingPosition.id,
					side: direction === 'short' || direction === 'no' || direction === 'unstake' ? 'sell' : 'buy',
					qty: parseFloat(quantity),
					price: parseFloat(entryPrice),
					at: new Date().toISOString(),
					fees: 0
				});

				dispatch('tradeCreated', { tradeId: existingPosition.id, symbol, assetType, addedToPosition: true });

				// Save image if uploaded for position additions
				if (uploadedImage) {
					try {
						const arrayBuffer = await uploadedImage.arrayBuffer();
						const imageData = Array.from(new Uint8Array(arrayBuffer));

						await invoke('save_image', {
							tradeId: existingPosition.id,
							imageData,
							fileName: uploadedImage.name,
							caption: null
						});
					} catch (imageError) {
						console.error('Failed to save image:', imageError);
						// Don't block trade creation if image save fails
					}
				}
			} else {
				// Create new trade
				const assetName = getAssetName();

				const assetId = await invoke<number>('create_asset', {
					symbol: symbol.trim(),
					venue,
					assetType,
					name: assetName
				});

				// Create trade with market type derived from asset type
				const marketType = assetType === 'prediction' ? 'prediction' : 'traditional';
				const newTradeId = await invoke<number>('create_trade', {
					assetId,
					openedAt: new Date().toISOString(),
					direction,
					marketType,
					notes: notes.trim() || null,
					leverage: leverage ? parseFloat(leverage) : null,
					initialEntryPrice: parseFloat(entryPrice),
					initialPositionSize: parseFloat(quantity)
				});

				// Create trade leg with entry price and quantity
				await invoke('create_trade_leg', {
					tradeId: newTradeId,
					side: direction === 'short' || direction === 'no' || direction === 'unstake' ? 'sell' : 'buy',
					qty: parseFloat(quantity),
					price: parseFloat(entryPrice),
					at: new Date().toISOString(),
					fees: 0
				});

				dispatch('tradeCreated', { tradeId: newTradeId, symbol, assetType });

				// Save image if uploaded (works for both new trades and position additions)
				if (uploadedImage) {
					try {
						const arrayBuffer = await uploadedImage.arrayBuffer();
						const imageData = Array.from(new Uint8Array(arrayBuffer));

						await invoke('save_image', {
							tradeId: newTradeId,
							imageData,
							fileName: uploadedImage.name,
							caption: null
						});
					} catch (imageError) {
						console.error('Failed to save image:', imageError);
						// Don't block trade creation if image save fails
					}
				}
			}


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
		} else if (event.key === 'v' && (event.metaKey || event.ctrlKey)) {
			// Handle paste will be caught by the clipboard event
			// This is just for documentation
		}
	}

	// Global paste handler for the modal
	function handleModalPaste(event: ClipboardEvent) {
		// Only handle paste if we're not in an input field
		const target = event.target as HTMLElement;
		if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') {
			return;
		}
		handlePaste(event);
	}

</script>

{#if isOpen}
	<!-- Modal backdrop -->
	<div
		class="fixed inset-0 bg-terminal-black bg-opacity-80 flex items-center justify-center z-50"
		on:click={closeModal}
		on:keydown={handleKeydown}
		on:paste={handleModalPaste}
		role="button"
		tabindex="0"
	>
		<!-- Modal content -->
		<div
			class="terminal-panel p-6 w-full max-w-md mx-4 max-h-[90vh] overflow-y-auto"
			on:click|stopPropagation
			role="dialog"
			aria-labelledby="modal-title"
			tabindex="0"
		>
			<div class="flex justify-between items-center mb-6 border-b border-terminal-border pb-4">
				<h2 id="modal-title" class="text-xl font-terminal text-terminal-text">QUICK ADD TRADE</h2>
				<button
					on:click={closeModal}
					class="text-terminal-muted hover:text-primary text-2xl leading-none font-terminal"
					aria-label="Close modal"
				>
					[X]
				</button>
			</div>

			<!-- Input Mode Toggle (only show if NLP enabled) -->
			{#if enableNlp}
				<div class="flex gap-2 mb-4 bg-terminal-dark p-1 terminal-border rounded">
					<button
						type="button"
						class="flex-1 px-4 py-2 terminal-border text-sm font-terminal transition-colors {inputMode === 'form'
							? 'bg-primary text-terminal-black'
							: 'text-terminal-muted hover:text-terminal-text'}"
						on:click={() => inputMode = 'form'}
					>
						[FORM] Manual
					</button>
					<button
						type="button"
						class="flex-1 px-4 py-2 terminal-border text-sm font-terminal transition-colors {inputMode === 'text'
							? 'bg-primary text-terminal-black'
							: 'text-terminal-muted hover:text-terminal-text'}"
						on:click={() => inputMode = 'text'}
					>
						[TEXT] Quick Entry
					</button>
				</div>
			{/if}

			{#if inputMode === 'text'}
				<!-- Text Input Mode -->
				<div class="space-y-4">
					<div>
						<label for="textInput" class="block text-sm font-terminal text-terminal-muted mb-2">
							[TEXT] ENTER TRADE (Natural Language)
						</label>
						<textarea
							id="textInput"
							bind:value={textInput}
							on:input={handleTextInput}
							placeholder="Examples:&#10;Long BTC at 45000, 0.5 size, 10x leverage on Binance&#10;Short TSLA 200 shares @ 250 on NYSE&#10;YES on Polymarket question 'Will X happen?' at 0.65"
							rows="4"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500 resize-none font-mono text-sm"
						></textarea>
						<p class="text-xs text-gray-400 mt-1">
							Type your trade in natural language. The system will automatically extract symbol, direction, price, quantity, etc.
						</p>
					</div>

					{#if isParsing}
						<div class="text-sm text-warning font-terminal">
							[PARSING...]
						</div>
					{/if}

					{#if parsedPreview && parsedPreview.confidence > 0.3}
						<!-- Parse Preview -->
						<div class="bg-green-900 bg-opacity-30 border border-green-500 rounded-lg p-4">
							<div class="flex items-center justify-between mb-2">
								<h3 class="text-sm font-semibold text-green-300">Parsed Trade</h3>
								<span class="text-xs bg-green-600 text-white px-2 py-1 rounded">
									{Math.round(parsedPreview.confidence * 100)}% confidence
								</span>
							</div>
							<div class="text-sm text-gray-200 space-y-1">
								<p><strong>Symbol:</strong> {parsedPreview.symbol}</p>
								<p><strong>Direction:</strong> {parsedPreview.direction.toUpperCase()}</p>
								<p><strong>Asset Type:</strong> {parsedPreview.assetType.toUpperCase()}</p>
								<p><strong>Venue:</strong> {parsedPreview.venue}</p>
								{#if parsedPreview.entryPrice}
									<p><strong>Entry Price:</strong> ${parsedPreview.entryPrice}</p>
								{/if}
								{#if parsedPreview.quantity}
									<p><strong>Quantity:</strong> {parsedPreview.quantity}</p>
								{/if}
								{#if parsedPreview.leverage}
									<p><strong>Leverage:</strong> {parsedPreview.leverage}x</p>
								{/if}
								{#if parsedPreview.notes}
									<p><strong>Notes:</strong> {parsedPreview.notes}</p>
								{/if}
							</div>
							<div class="flex gap-2 mt-4">
								<button
									type="button"
									on:click={useParsedTrade}
									class="flex-1 px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded text-sm font-medium transition-colors"
								>
									Use This Trade
								</button>
								<button
									type="button"
									on:click={clearTextInput}
									class="px-4 py-2 bg-gray-600 hover:bg-gray-700 text-white rounded text-sm font-medium transition-colors"
								>
									Clear
								</button>
							</div>
						</div>
					{/if}

					{#if parseErrors.length > 0 && !parsedPreview}
						<!-- Parse Errors -->
						<div class="bg-red-900 bg-opacity-30 border border-red-500 rounded-lg p-4">
							<h3 class="text-sm font-semibold text-red-300 mb-2">Could not parse input</h3>
							<ul class="text-xs text-gray-300 space-y-1">
								{#each parseErrors as error}
									<li>• {error}</li>
								{/each}
							</ul>
							<p class="text-xs text-gray-400 mt-2">
								Try switching to manual form mode or check the examples above.
							</p>
						</div>
					{/if}
				</div>
			{:else}
			<!-- Form Mode -->
			<form on:submit|preventDefault={handleSubmit} class="space-y-4">
				<!-- Asset Type Selector -->
				<div>
					<label class="block text-sm font-terminal text-terminal-muted mb-2">
						ASSET TYPE
					</label>
					<div class="grid grid-cols-2 lg:grid-cols-4 gap-2">
						<button
							type="button"
							class="px-4 py-2 terminal-border text-sm font-terminal transition-colors {assetType === 'stock'
								? 'bg-primary text-terminal-black'
								: 'bg-terminal-dark text-terminal-muted hover:bg-terminal-panel'}"
							on:click={() => assetType = 'stock'}
						>
							[STK] STOCK
						</button>
						<button
							type="button"
							class="px-4 py-2 terminal-border text-sm font-terminal transition-colors {assetType === 'crypto'
								? 'bg-primary text-terminal-black'
								: 'bg-terminal-dark text-terminal-muted hover:bg-terminal-panel'}"
							on:click={() => assetType = 'crypto'}
						>
							[BTC] CRYPTO
						</button>
						<button
							type="button"
							class="px-4 py-2 terminal-border text-sm font-terminal transition-colors {assetType === 'prediction'
								? 'bg-warning text-terminal-black'
								: 'bg-terminal-dark text-terminal-muted hover:bg-terminal-panel'}"
							on:click={() => assetType = 'prediction'}
						>
							[?] PREDICTION
						</button>
						<button
							type="button"
							class="px-4 py-2 terminal-border text-sm font-terminal transition-colors {assetType === 'defi'
								? 'bg-success text-terminal-black'
								: 'bg-terminal-dark text-terminal-muted hover:bg-terminal-panel'}"
							on:click={() => assetType = 'defi'}
						>
							[DFI] DEFI
						</button>
					</div>
				</div>

				<!-- Symbol -->
				<div>
					<label for="symbol" class="block text-sm font-medium text-gray-300 mb-1">
						{assetType === 'prediction' ? 'Market Symbol/ID' :
						 assetType === 'defi' ? 'Pool/Protocol Token' : 'Symbol'}
					</label>
					<input
						id="symbol"
						type="text"
						bind:value={symbol}
						placeholder={assetType === 'prediction' ? 'e.g., TRUMP-2024, BTC-100K' :
									assetType === 'defi' ? 'e.g., AAVE-USDC, UNI-ETH' :
									assetType === 'crypto' ? 'e.g., BTC, ETH, SOL' : 'e.g., AAPL, TSLA, NVDA'}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						required
					/>
				</div>

				{#if assetType === 'prediction'}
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

				{#if assetType === 'defi'}
					<!-- Protocol for DeFi -->
					<div>
						<label for="protocol" class="block text-sm font-medium text-gray-300 mb-1">
							Protocol
						</label>
						<input
							id="protocol"
							type="text"
							bind:value={protocol}
							placeholder="e.g., Aave, Uniswap, Compound"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						/>
					</div>

					<!-- Pool Token for DeFi -->
					<div>
						<label for="poolToken" class="block text-sm font-medium text-gray-300 mb-1">
							Pool Token (Optional)
						</label>
						<input
							id="poolToken"
							type="text"
							bind:value={poolToken}
							placeholder="e.g., USDC, ETH-USDC LP"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						/>
					</div>

					<!-- APY for DeFi -->
					<div>
						<label for="apy" class="block text-sm font-medium text-gray-300 mb-1">
							Current APY (%)
						</label>
						<input
							id="apy"
							type="number"
							step="0.01"
							bind:value={apy}
							placeholder="e.g., 5.25"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						/>
					</div>
				{/if}

				<!-- Venue -->
				<div>
					<label for="venue" class="block text-sm font-medium text-gray-300 mb-1">
						{assetType === 'prediction' ? 'Platform' :
						 assetType === 'defi' ? 'Blockchain' : 'Exchange/Venue'}
					</label>
					<select
						id="venue"
						bind:value={venue}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white focus:outline-none focus:border-blue-500"
					>
						{#each availableVenues as v}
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
						{#if assetType === 'prediction'}
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'yes'
									? 'bg-green-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'yes'}
							>
	[Y] YES
							</button>
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'no'
									? 'bg-red-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'no'}
							>
								[N] NO
							</button>
						{:else if assetType === 'defi'}
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'stake'
									? 'bg-green-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'stake'}
							>
								[S] STAKE
							</button>
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'unstake'
									? 'bg-red-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'unstake'}
							>
								[U] UNSTAKE
							</button>
						{:else}
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'long'
									? 'bg-green-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'long'}
							>
								[+] LONG
							</button>
							<button
								type="button"
								class="px-4 py-2 rounded text-sm font-medium transition-colors {direction === 'short'
									? 'bg-red-600 text-white'
									: 'bg-gray-700 text-gray-300 hover:bg-gray-600'}"
								on:click={() => direction = 'short'}
							>
								[-] SHORT
							</button>
						{/if}
					</div>
				</div>

				<!-- Leverage (only for crypto) -->
				{#if assetType === 'crypto'}
					<div>
						<label for="leverage" class="block text-sm font-medium text-gray-300 mb-1">
							Leverage (Optional)
						</label>
						<input
							id="leverage"
							type="number"
							step="0.1"
							min="1"
							max="125"
							bind:value={leverage}
							placeholder="e.g., 10, 20, 50"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
						/>
						<p class="text-xs text-gray-400 mt-1">Leave empty for spot trading (1x leverage)</p>
					</div>
				{/if}

				<!-- Existing Position Option -->
				{#if showAddToPositionOption && existingPosition}
					<div class="bg-blue-900 bg-opacity-30 border border-blue-500 rounded-lg p-4">
						<div class="flex items-center justify-between mb-2">
							<h3 class="text-sm font-semibold text-blue-300">Existing Position Found</h3>
							<span class="text-xs bg-blue-600 text-white px-2 py-1 rounded">
								{existingPosition.current_position_size || 'N/A'} @ ${existingPosition.avg_entry_price?.toFixed(2) || 'N/A'}
							</span>
						</div>
						<p class="text-xs text-gray-300 mb-3">
							You have an open {existingPosition.direction} position for {existingPosition.symbol}
						</p>
						<div class="flex items-center space-x-2">
							<input
								type="checkbox"
								id="addToPosition"
								bind:checked={addToExistingPosition}
								class="w-4 h-4 text-blue-600 bg-gray-700 border-gray-600 rounded focus:ring-blue-500"
							/>
							<label for="addToPosition" class="text-sm text-gray-300">
								Add to existing position (position averaging)
							</label>
						</div>
					</div>
				{/if}

				<div class="grid grid-cols-2 gap-4">
					<!-- Entry Price -->
					<div>
						<label for="entryPrice" class="block text-sm font-medium text-gray-300 mb-1">
							{assetType === 'prediction' ? 'Entry Odds' :
							 assetType === 'defi' ? 'Token Price' : 'Entry Price'}
						</label>
						<input
							id="entryPrice"
							type="number"
							step="0.01"
							bind:value={entryPrice}
							placeholder={assetType === 'prediction' ? '0.65' :
										assetType === 'defi' ? '1.00' : '100.00'}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded text-white placeholder-gray-400 focus:outline-none focus:border-blue-500"
							required
						/>
					</div>

					<!-- Quantity -->
					<div>
						<label for="quantity" class="block text-sm font-medium text-gray-300 mb-1">
							{assetType === 'prediction' ? 'Shares/Amount' :
							 assetType === 'defi' ? 'Amount ($)' : 'Quantity'}
						</label>
						<input
							id="quantity"
							type="number"
							step="0.01"
							bind:value={quantity}
							placeholder={assetType === 'prediction' ? '100' :
										assetType === 'defi' ? '1000' : '10'}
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
						on:paste={handlePaste}
					></textarea>
				</div>

				<!-- Screenshot/Chart Upload -->
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">
						[IMG] TRADE CHART/SCREENSHOT (OPTIONAL)
					</label>

					{#if imagePreview}
						<!-- Image Preview -->
						<div class="relative">
							<img
								src={imagePreview}
								alt="Trade screenshot"
								class="w-full max-h-48 object-contain bg-gray-900 rounded-lg border border-gray-600"
							/>
							<button
								type="button"
								on:click={removeImage}
								class="absolute top-2 right-2 bg-red-600 hover:bg-red-700 text-white rounded-full w-6 h-6 flex items-center justify-center text-sm"
								aria-label="Remove image"
							>
								×
							</button>
							{#if isAnalyzingImage}
								<div class="absolute inset-0 bg-black bg-opacity-50 flex items-center justify-center">
									<div class="text-warning font-terminal text-sm">
										[ANALYZING CHART...]
									</div>
								</div>
							{/if}
						</div>

						<!-- Image Analysis Results -->
						{#if imageAnalysisResult && !isAnalyzingImage}
							{#if imageAnalysisResult.arrow.found}
								<div class="mt-2 bg-green-900 bg-opacity-30 border border-green-500 rounded-lg p-3">
									<div class="flex items-center justify-between mb-1">
										<span class="text-xs font-semibold text-green-300">✓ Green Arrow Detected</span>
										<span class="text-xs text-gray-400">
											{Math.round(imageAnalysisResult.arrow.confidence * 100)}% confidence
										</span>
									</div>
									{#if imageAnalysisResult.price.found && imageAnalysisResult.price.price}
										<div class="text-xs text-gray-200 mt-1">
											Detected Entry Price: <strong>${imageAnalysisResult.price.price.toFixed(2)}</strong>
											<span class="text-gray-400 ml-2">
												({Math.round(imageAnalysisResult.price.confidence * 100)}% confidence)
											</span>
										</div>
										{#if !entryPrice || parseFloat(entryPrice) === 0}
											<button
												type="button"
												on:click={() => entryPrice = imageAnalysisResult!.price.price!.toFixed(2)}
												class="mt-2 text-xs px-2 py-1 bg-green-600 hover:bg-green-700 text-white rounded"
											>
												Use Detected Price
											</button>
										{/if}
									{:else}
										<div class="text-xs text-gray-400 mt-1">
											Could not auto-detect price. Please enter manually.
										</div>
									{/if}
								</div>
							{:else}
								<div class="mt-2 bg-yellow-900 bg-opacity-30 border border-yellow-500 rounded-lg p-3">
									<span class="text-xs text-yellow-300">
										No green arrow detected. Chart analysis not available.
									</span>
								</div>
							{/if}
						{/if}
					{:else}
						<!-- Upload Area -->
						<div
							class="border-2 border-dashed rounded-lg p-6 text-center transition-colors {isDragOver
								? 'border-blue-500 bg-blue-900 bg-opacity-20'
								: 'border-gray-600 hover:border-gray-500'}"
							on:dragover={handleDragOver}
							on:dragleave={handleDragLeave}
							on:drop={handleDrop}
							role="button"
							tabindex="0"
						>
							<svg class="w-10 h-10 mx-auto mb-3 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
								<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
							</svg>
							<p class="text-gray-300 mb-2">
								<strong>Drop</strong> an image here, <strong>paste</strong> from clipboard (Cmd+V), or
							</p>
							<input
								type="file"
								accept="image/*"
								on:change={handleFileSelect}
								class="hidden"
								id="imageFile"
							/>
							<label
								for="imageFile"
								class="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded cursor-pointer transition-colors inline-block text-white font-medium"
							>
								Choose File
							</label>
							<p class="text-xs text-gray-500 mt-2">PNG, JPG, GIF up to 10MB</p>
						</div>
					{/if}
				</div>

				<!-- Actions -->
				<div class="flex gap-3 pt-4">
					<button
						type="button"
						on:click={closeModal}
						class="flex-1 px-4 py-2 bg-terminal-dark hover:bg-terminal-panel text-terminal-text terminal-border font-terminal transition-colors"
						disabled={isSubmitting}
					>
						Cancel
					</button>
					<button
						type="submit"
						class="flex-1 px-4 py-2 bg-primary hover:bg-primary disabled:bg-terminal-dark disabled:opacity-50 text-terminal-black terminal-border font-terminal transition-colors"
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
			{/if}
		</div>
	</div>
{/if}