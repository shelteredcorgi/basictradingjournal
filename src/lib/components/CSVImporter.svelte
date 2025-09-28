<script lang="ts">
	import { invoke } from '@tauri-apps/api/tauri';
	import { createEventDispatcher } from 'svelte';

	export let isOpen = false;

	const dispatch = createEventDispatcher();

	interface CSVColumn {
		name: string;
		example: string;
		mapped: string;
	}

	interface TradeRecord {
		symbol: string;
		side: string;
		quantity: number;
		price: number;
		date: string;
		fees?: number;
		venue?: string;
		notes?: string;
	}

	let currentStep = 1;
	let csvContent = '';
	let csvFile: File | null = null;
	let detectedColumns: CSVColumn[] = [];
	let parsedData: string[][] = [];
	let previewTrades: TradeRecord[] = [];
	let importResults: { success: number; errors: string[] } | null = null;
	let loading = false;

	// Predefined broker templates
	const brokerTemplates: Record<string, Record<string, string>> = {
		'Interactive Brokers': {
			symbol: 'Symbol',
			side: 'Side',
			quantity: 'Quantity',
			price: 'Price',
			date: 'Date/Time',
			fees: 'Commission',
			venue: 'Exchange'
		},
		'TD Ameritrade': {
			symbol: 'SYMBOL',
			side: 'INSTRUCTION',
			quantity: 'QUANTITY',
			price: 'PRICE',
			date: 'EXEC TIME',
			fees: 'FEES'
		},
		'Schwab': {
			symbol: 'Symbol',
			side: 'Action',
			quantity: 'Quantity',
			price: 'Price',
			date: 'Date',
			fees: 'Fees & Comm'
		},
		'E*TRADE': {
			symbol: 'Symbol',
			side: 'Quantity',
			quantity: 'Qty',
			price: 'Price Executed',
			date: 'Date Acquired',
			fees: 'Commission'
		},
		'Custom': {}
	};

	let selectedTemplate = 'Custom';

	// Column mapping options
	const mappingOptions = [
		{ value: '', label: '-- Not Mapped --' },
		{ value: 'symbol', label: 'Symbol' },
		{ value: 'side', label: 'Side (Buy/Sell)' },
		{ value: 'quantity', label: 'Quantity' },
		{ value: 'price', label: 'Price' },
		{ value: 'date', label: 'Date/Time' },
		{ value: 'fees', label: 'Fees/Commission' },
		{ value: 'venue', label: 'Exchange/Venue' },
		{ value: 'notes', label: 'Notes' },
		{ value: 'ignore', label: 'Ignore Column' }
	];

	function handleFileUpload(event: Event) {
		const input = event.target as HTMLInputElement;
		const file = input.files?.[0];

		if (file && file.type === 'text/csv') {
			csvFile = file;
			const reader = new FileReader();
			reader.onload = (e) => {
				csvContent = e.target?.result as string;
				parseCSV();
				currentStep = 2;
			};
			reader.readAsText(file);
		} else {
			alert('Please select a valid CSV file');
		}
	}

	function parseCSV() {
		const lines = csvContent.trim().split('\n');
		if (lines.length < 2) {
			alert('CSV file must have at least a header row and one data row');
			return;
		}

		// Parse header and sample data
		const headers = parseCSVLine(lines[0]);
		const sampleRow = lines.length > 1 ? parseCSVLine(lines[1]) : [];

		detectedColumns = headers.map((header, index) => ({
			name: header,
			example: sampleRow[index] || '',
			mapped: ''
		}));

		// Parse all data
		parsedData = lines.slice(1).map(line => parseCSVLine(line));
	}

	function parseCSVLine(line: string): string[] {
		const result = [];
		let current = '';
		let inQuotes = false;

		for (let i = 0; i < line.length; i++) {
			const char = line[i];
			if (char === '"') {
				inQuotes = !inQuotes;
			} else if (char === ',' && !inQuotes) {
				result.push(current.trim());
				current = '';
			} else {
				current += char;
			}
		}
		result.push(current.trim());
		return result;
	}

	function applyTemplate() {
		if (selectedTemplate === 'Custom') return;

		const template = brokerTemplates[selectedTemplate];
		detectedColumns.forEach(col => {
			const mapping = Object.entries(template).find(([_, value]) =>
				col.name.toLowerCase().includes(value.toLowerCase()) ||
				value.toLowerCase().includes(col.name.toLowerCase())
			);
			col.mapped = mapping ? mapping[0] : '';
		});
	}

	function validateMapping(): boolean {
		const requiredFields = ['symbol', 'side', 'quantity', 'price', 'date'];
		const mappedFields = detectedColumns.map(col => col.mapped).filter(m => m);

		const missing = requiredFields.filter(field => !mappedFields.includes(field));
		if (missing.length > 0) {
			alert(`Missing required field mappings: ${missing.join(', ')}`);
			return false;
		}

		return true;
	}

	function generatePreview() {
		if (!validateMapping()) return;

		const columnMap: Record<string, number> = {};
		detectedColumns.forEach((col, index) => {
			if (col.mapped && col.mapped !== 'ignore') {
				columnMap[col.mapped] = index;
			}
		});

		previewTrades = parsedData.slice(0, 10).map(row => {
			const trade: any = {};

			Object.entries(columnMap).forEach(([field, index]) => {
				const value = row[index as number] || '';

				switch (field) {
					case 'symbol':
						trade.symbol = value.toUpperCase();
						break;
					case 'side':
						// Normalize buy/sell values
						const normalized = value.toLowerCase();
						if (normalized.includes('buy') || normalized.includes('long') || normalized === 'b') {
							trade.side = 'buy';
						} else if (normalized.includes('sell') || normalized.includes('short') || normalized === 's') {
							trade.side = 'sell';
						} else {
							trade.side = value;
						}
						break;
					case 'quantity':
						trade.quantity = parseFloat(value.replace(/[,$]/g, '')) || 0;
						break;
					case 'price':
						trade.price = parseFloat(value.replace(/[,$]/g, '')) || 0;
						break;
					case 'date':
						trade.date = formatDate(value);
						break;
					case 'fees':
						trade.fees = parseFloat(value.replace(/[,$]/g, '')) || 0;
						break;
					case 'venue':
						trade.venue = value || 'UNKNOWN';
						break;
					case 'notes':
						trade.notes = value;
						break;
				}
			});

			return trade;
		});

		currentStep = 3;
	}

	function formatDate(dateStr: string): string {
		try {
			const date = new Date(dateStr);
			return date.toISOString();
		} catch {
			return new Date().toISOString();
		}
	}

	async function importTrades() {
		if (!validateMapping()) return;

		loading = true;
		let successCount = 0;
		const errors: string[] = [];

		try {
			const columnMap: Record<string, number> = {};
			detectedColumns.forEach((col, index) => {
				if (col.mapped && col.mapped !== 'ignore') {
					columnMap[col.mapped] = index;
				}
			});

			// Group trades by symbol to create assets and trades
			const tradesBySymbol = new Map<string, any[]>();

			for (const row of parsedData) {
				try {
					const trade: any = {};

					Object.entries(columnMap).forEach(([field, index]) => {
						const value = row[index as number] || '';

						switch (field) {
							case 'symbol':
								trade.symbol = value.toUpperCase();
								break;
							case 'side':
								const normalized = value.toLowerCase();
								if (normalized.includes('buy') || normalized.includes('long') || normalized === 'b') {
									trade.side = 'buy';
								} else if (normalized.includes('sell') || normalized.includes('short') || normalized === 's') {
									trade.side = 'sell';
								} else {
									trade.side = value;
								}
								break;
							case 'quantity':
								trade.quantity = parseFloat(value.replace(/[,$]/g, '')) || 0;
								break;
							case 'price':
								trade.price = parseFloat(value.replace(/[,$]/g, '')) || 0;
								break;
							case 'date':
								trade.date = formatDate(value);
								break;
							case 'fees':
								trade.fees = parseFloat(value.replace(/[,$]/g, '')) || 0;
								break;
							case 'venue':
								trade.venue = value || 'UNKNOWN';
								break;
							case 'notes':
								trade.notes = value;
								break;
						}
					});

					if (!trade.symbol || !trade.side || !trade.quantity || !trade.price) {
						throw new Error(`Invalid trade data: missing required fields`);
					}

					if (!tradesBySymbol.has(trade.symbol)) {
						tradesBySymbol.set(trade.symbol, []);
					}
					tradesBySymbol.get(trade.symbol)!.push(trade);

				} catch (error) {
					const errorMessage = error instanceof Error ? error.message : 'Unknown error';
					errors.push(`Row ${parsedData.indexOf(row) + 2}: ${errorMessage}`);
				}
			}

			// Import trades for each symbol
			for (const [symbol, trades] of tradesBySymbol) {
				try {
					// Create asset if it doesn't exist
					let assetId: number;
					try {
						assetId = await invoke<number>('create_asset', {
							symbol: symbol,
							venue: trades[0].venue || 'UNKNOWN',
							assetType: 'stock',
							name: null
						});
					} catch {
						// Asset might already exist, that's OK
						// We'll need to get the asset ID another way
						// For now, we'll skip this symbol
						errors.push(`Failed to create/find asset for ${symbol}`);
						continue;
					}

					// Sort trades by date
					trades.sort((a, b) => new Date(a.date).getTime() - new Date(b.date).getTime());

					// Create trade record for the first leg
					const firstTrade = trades[0];
					const tradeId = await invoke<number>('create_trade', {
						assetId: assetId,
						openedAt: firstTrade.date,
						direction: firstTrade.side === 'buy' ? 'long' : 'short',
						marketType: 'traditional',
						notes: firstTrade.notes || `Imported from CSV: ${csvFile?.name}`
					});

					// Add all legs to the trade
					for (const trade of trades) {
						await invoke('create_trade_leg', {
							tradeId: tradeId,
							side: trade.side,
							qty: trade.quantity,
							price: trade.price,
							at: trade.date,
							fees: trade.fees || null
						});
					}

					successCount += trades.length;

				} catch (error) {
					const errorMessage = error instanceof Error ? error.message : 'Unknown error';
					errors.push(`Symbol ${symbol}: ${errorMessage}`);
				}
			}

			importResults = { success: successCount, errors };
			currentStep = 4;

			// Notify parent component to refresh data
			dispatch('importComplete');

		} catch (error) {
			const errorMessage = error instanceof Error ? error.message : 'Unknown error';
			alert(`Import failed: ${errorMessage}`);
		} finally {
			loading = false;
		}
	}

	function resetWizard() {
		currentStep = 1;
		csvContent = '';
		csvFile = null;
		detectedColumns = [];
		parsedData = [];
		previewTrades = [];
		importResults = null;
		selectedTemplate = 'Custom';
	}

	function close() {
		isOpen = false;
		resetWizard();
	}
</script>

{#if isOpen}
	<div class="fixed inset-0 bg-black bg-opacity-50 z-50 flex items-center justify-center p-4">
		<div class="bg-gray-800 rounded-lg shadow-xl max-w-6xl w-full max-h-[90vh] overflow-hidden">
			<!-- Header -->
			<div class="flex items-center justify-between p-6 border-b border-gray-700">
				<div>
					<h2 class="text-xl font-semibold text-white">CSV Data Importer</h2>
					<p class="text-gray-400 text-sm mt-1">Import trades from broker CSV files</p>
				</div>
				<button
					on:click={close}
					class="text-gray-400 hover:text-white transition-colors"
					aria-label="Close CSV Importer"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
					</svg>
				</button>
			</div>

			<!-- Progress Steps -->
			<div class="px-6 py-4 bg-gray-750">
				<div class="flex items-center justify-between">
					{#each ['Upload', 'Map Columns', 'Preview', 'Import'] as step, i}
						<div class="flex items-center {i < 3 ? 'flex-1' : ''}">
							<div class="flex items-center justify-center w-8 h-8 rounded-full border-2 transition-colors
								{currentStep > i + 1 ? 'bg-green-600 border-green-600 text-white' :
								 currentStep === i + 1 ? 'bg-blue-600 border-blue-600 text-white' :
								 'border-gray-600 text-gray-400'}">
								{#if currentStep > i + 1}
									<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
										<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
									</svg>
								{:else}
									{i + 1}
								{/if}
							</div>
							<span class="ml-2 text-sm {currentStep >= i + 1 ? 'text-white' : 'text-gray-400'}">{step}</span>
							{#if i < 3}
								<div class="flex-1 h-px bg-gray-600 mx-4"></div>
							{/if}
						</div>
					{/each}
				</div>
			</div>

			<!-- Content -->
			<div class="p-6 overflow-y-auto max-h-[60vh]">
				{#if currentStep === 1}
					<!-- Step 1: Upload CSV -->
					<div class="space-y-6">
						<div>
							<h3 class="text-lg font-medium text-white mb-4">Upload CSV File</h3>
							<div class="border-2 border-dashed border-gray-600 rounded-lg p-8 text-center">
								<svg class="w-12 h-12 mx-auto mb-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
									<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
								</svg>
								<p class="text-gray-300 mb-4">Select your broker's CSV export file</p>
								<input
									type="file"
									accept=".csv"
									on:change={handleFileUpload}
									class="hidden"
									id="csvFile"
								/>
								<label
									for="csvFile"
									class="bg-blue-600 hover:bg-blue-700 px-6 py-2 rounded cursor-pointer transition-colors inline-block text-white font-medium"
								>
									Choose CSV File
								</label>
							</div>
						</div>

						<!-- Supported Brokers -->
						<div class="bg-blue-900 bg-opacity-30 rounded-lg p-4">
							<h4 class="text-blue-400 font-medium mb-2">📊 Supported Brokers</h4>
							<div class="grid grid-cols-2 md:grid-cols-4 gap-2 text-sm text-gray-300">
								<div>• Interactive Brokers</div>
								<div>• TD Ameritrade</div>
								<div>• Charles Schwab</div>
								<div>• E*TRADE</div>
							</div>
							<p class="text-xs text-gray-400 mt-2">Custom CSV formats are also supported with manual column mapping.</p>
						</div>
					</div>

				{:else if currentStep === 2}
					<!-- Step 2: Map Columns -->
					<div class="space-y-6">
						<div class="flex justify-between items-center">
							<h3 class="text-lg font-medium text-white">Map CSV Columns</h3>
							<div class="flex items-center gap-4">
								<label for="broker-template" class="text-sm text-gray-300">Broker Template:</label>
								<select
									id="broker-template"
									bind:value={selectedTemplate}
									on:change={applyTemplate}
									class="px-3 py-1 bg-gray-700 border border-gray-600 rounded text-white text-sm"
								>
									{#each Object.keys(brokerTemplates) as template}
										<option value={template}>{template}</option>
									{/each}
								</select>
							</div>
						</div>

						<div class="overflow-x-auto">
							<table class="w-full">
								<thead>
									<tr class="text-left text-xs font-medium text-gray-400 uppercase">
										<th class="px-4 py-3">CSV Column</th>
										<th class="px-4 py-3">Example Data</th>
										<th class="px-4 py-3">Map To Field</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-gray-700">
									{#each detectedColumns as column, i}
										<tr>
											<td class="px-4 py-3 text-white font-medium">{column.name}</td>
											<td class="px-4 py-3 text-gray-300 max-w-xs truncate">{column.example}</td>
											<td class="px-4 py-3">
												<select
													bind:value={column.mapped}
													class="w-full px-3 py-1 bg-gray-700 border border-gray-600 rounded text-white text-sm"
												>
													{#each mappingOptions as option}
														<option value={option.value}>{option.label}</option>
													{/each}
												</select>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>

						<div class="bg-yellow-900 bg-opacity-30 rounded-lg p-4">
							<h4 class="text-yellow-400 font-medium mb-2">⚠️ Required Fields</h4>
							<p class="text-sm text-gray-300">Symbol, Side (Buy/Sell), Quantity, Price, and Date must be mapped for successful import.</p>
						</div>

						<div class="flex gap-3">
							<button
								on:click={generatePreview}
								class="bg-blue-600 hover:bg-blue-700 px-6 py-2 rounded font-medium transition-colors"
							>
								Generate Preview
							</button>
							<button
								on:click={() => currentStep = 1}
								class="bg-gray-600 hover:bg-gray-700 px-6 py-2 rounded font-medium transition-colors"
							>
								Back
							</button>
						</div>
					</div>

				{:else if currentStep === 3}
					<!-- Step 3: Preview -->
					<div class="space-y-6">
						<h3 class="text-lg font-medium text-white">Preview Imported Trades</h3>

						<div class="bg-gray-700 p-4 rounded-lg">
							<div class="grid grid-cols-3 gap-4 text-center">
								<div>
									<div class="text-2xl font-bold text-blue-400">{parsedData.length}</div>
									<div class="text-sm text-gray-400">Total Rows</div>
								</div>
								<div>
									<div class="text-2xl font-bold text-green-400">{previewTrades.length}</div>
									<div class="text-sm text-gray-400">Preview (First 10)</div>
								</div>
								<div>
									<div class="text-2xl font-bold text-yellow-400">{new Set(previewTrades.map(t => t.symbol)).size}</div>
									<div class="text-sm text-gray-400">Unique Symbols</div>
								</div>
							</div>
						</div>

						<div class="overflow-x-auto">
							<table class="w-full">
								<thead>
									<tr class="text-left text-xs font-medium text-gray-400 uppercase">
										<th class="px-4 py-3">Symbol</th>
										<th class="px-4 py-3">Side</th>
										<th class="px-4 py-3">Quantity</th>
										<th class="px-4 py-3">Price</th>
										<th class="px-4 py-3">Date</th>
										<th class="px-4 py-3">Fees</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-gray-700">
									{#each previewTrades as trade}
										<tr>
											<td class="px-4 py-3 text-white font-medium">{trade.symbol}</td>
											<td class="px-4 py-3">
												<span class="px-2 py-1 rounded text-xs {trade.side === 'buy' ? 'bg-green-600' : 'bg-red-600'}">
													{trade.side.toUpperCase()}
												</span>
											</td>
											<td class="px-4 py-3 text-white">{trade.quantity}</td>
											<td class="px-4 py-3 text-white">${trade.price.toFixed(2)}</td>
											<td class="px-4 py-3 text-gray-300">{new Date(trade.date).toLocaleDateString()}</td>
											<td class="px-4 py-3 text-gray-300">{trade.fees ? `$${trade.fees.toFixed(2)}` : '—'}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>

						<div class="flex gap-3">
							<button
								on:click={importTrades}
								disabled={loading}
								class="bg-green-600 hover:bg-green-700 disabled:bg-gray-600 px-6 py-2 rounded font-medium transition-colors flex items-center gap-2"
							>
								{#if loading}
									<div class="animate-spin rounded-full h-4 w-4 border-b-2 border-white"></div>
									Importing...
								{:else}
									Import {parsedData.length} Trades
								{/if}
							</button>
							<button
								on:click={() => currentStep = 2}
								disabled={loading}
								class="bg-gray-600 hover:bg-gray-700 disabled:bg-gray-700 px-6 py-2 rounded font-medium transition-colors"
							>
								Back
							</button>
						</div>
					</div>

				{:else if currentStep === 4}
					<!-- Step 4: Results -->
					<div class="space-y-6">
						<h3 class="text-lg font-medium text-white">Import Results</h3>

						{#if importResults}
							<div class="grid grid-cols-2 gap-4">
								<div class="bg-green-900 bg-opacity-30 rounded-lg p-4 text-center">
									<div class="text-3xl font-bold text-green-400">{importResults.success}</div>
									<div class="text-sm text-green-300">Trades Imported</div>
								</div>
								<div class="bg-red-900 bg-opacity-30 rounded-lg p-4 text-center">
									<div class="text-3xl font-bold text-red-400">{importResults.errors.length}</div>
									<div class="text-sm text-red-300">Errors</div>
								</div>
							</div>

							{#if importResults.errors.length > 0}
								<div class="bg-red-900 bg-opacity-20 rounded-lg p-4">
									<h4 class="text-red-400 font-medium mb-2">Import Errors</h4>
									<div class="max-h-40 overflow-y-auto">
										{#each importResults.errors as error}
											<div class="text-sm text-red-300 mb-1">• {error}</div>
										{/each}
									</div>
								</div>
							{/if}
						{/if}

						<div class="flex gap-3">
							<button
								on:click={close}
								class="bg-blue-600 hover:bg-blue-700 px-6 py-2 rounded font-medium transition-colors"
							>
								Done
							</button>
							<button
								on:click={resetWizard}
								class="bg-gray-600 hover:bg-gray-700 px-6 py-2 rounded font-medium transition-colors"
							>
								Import Another File
							</button>
						</div>
					</div>
				{/if}
			</div>
		</div>
	</div>
{/if}