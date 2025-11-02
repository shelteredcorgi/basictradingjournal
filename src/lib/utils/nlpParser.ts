/**
 * NLP Parser for Trade Entry
 * Parses natural language input to extract trade information
 */

export interface ParsedTrade {
	symbol: string;
	direction: 'long' | 'short' | 'yes' | 'no' | 'stake' | 'unstake';
	assetType: 'stock' | 'crypto' | 'prediction' | 'defi';
	venue: string;
	entryPrice: number | null;
	quantity: number | null;
	leverage: number | null;
	notes: string;
	confidence: number; // 0-1, how confident we are in the parse
}

export interface ParseResult {
	trade: ParsedTrade | null;
	errors: string[];
	rawInput: string;
}

/**
 * Main parser function
 */
export function parseTradeInput(input: string): ParseResult {
	const normalized = normalizeInput(input);
	const errors: string[] = [];
	
	let parsed: ParsedTrade | null = null;
	let bestConfidence = 0;

	// Try different parsing strategies
	const strategies = [
		() => parseStandardFormat(normalized),
		() => parseVerboseFormat(normalized),
		() => parseShortFormat(normalized),
		() => parsePredictionMarket(normalized),
	];

	for (const strategy of strategies) {
		try {
			const result = strategy();
			if (result && result.confidence > bestConfidence) {
				parsed = result;
				bestConfidence = result.confidence;
			}
		} catch (error) {
			errors.push(`Parse strategy failed: ${error}`);
		}
	}

	if (!parsed || bestConfidence < 0.3) {
		return {
			trade: null,
			errors: errors.length > 0 ? errors : ['Could not parse trade input. Please use manual form.'],
			rawInput: input
		};
	}

	return {
		trade: parsed,
		errors: [],
		rawInput: input
	};
}

/**
 * Normalize input - remove extra spaces, lowercase, etc.
 */
function normalizeInput(input: string): string {
	return input
		.toLowerCase()
		.replace(/\s+/g, ' ')
		.trim();
}

/**
 * Parse standard format: "Long BTC at 45000, 0.5 size, 10x leverage on Binance"
 */
function parseStandardFormat(input: string): ParsedTrade | null {
	const directionMatch = input.match(/\b(long|short|buy|sell|yes|no|stake|unstake)\b/i);
	if (!directionMatch) return null;

	const direction = normalizeDirection(directionMatch[1]);
	if (!direction) return null;

	// Extract symbol (usually after direction or at start)
	let symbol = '';
	const symbolPatterns = [
		/\b([A-Z]{1,5}|[A-Z]{3,10})\b/, // Uppercase tickers
		/\b([a-z]{1,5}|[a-z]{3,10})\b/, // Lowercase tickers
		/btc|eth|sol|usd|usdc|usdt/i, // Common crypto
		/aapl|tsla|nvda|msft|googl/i, // Common stocks
	];

	for (const pattern of symbolPatterns) {
		const match = input.match(pattern);
		if (match) {
			symbol = match[1].toUpperCase();
			break;
		}
	}

	if (!symbol) {
		// Try to extract symbol from common positions
		const words = input.split(/\s+/);
		for (let i = 0; i < words.length; i++) {
			const word = words[i];
			if (word.match(/^[A-Z]{1,5}$/) || word.match(/^(btc|eth|sol|usd|usdc|usdt)$/i)) {
				symbol = word.toUpperCase();
				break;
			}
		}
	}

	if (!symbol) return null;

	// Extract price (numbers with $ or "at X" or "@ X")
	let entryPrice: number | null = null;
	const pricePatterns = [
		/@\s*\$?([\d,]+(?:\.\d+)?(?:k|m)?)/i, // @ $45000 or @ 45k
		/at\s*\$?([\d,]+(?:\.\d+)?(?:k|m)?)/i, // at $45000 or at 45k
		/price[:\s]*\$?([\d,]+(?:\.\d+)?(?:k|m)?)/i,
		/\$([\d,]+(?:\.\d+)?)/, // $45000
	];

	for (const pattern of pricePatterns) {
		const match = input.match(pattern);
		if (match) {
			entryPrice = parseNumber(match[1]);
			if (entryPrice) break;
		}
	}

	// Extract quantity/size
	let quantity: number | null = null;
	const qtyPatterns = [
		/(?:size|qty|quantity|shares|amount)[:\s]*([\d,]+(?:\.\d+)?)/i,
		/\b(\d+(?:\.\d+)?)\s*(?:shares?|units?|size)\b/i,
		/\b(\d+(?:\.\d+)?)\s*(?:@|at)/i, // Number before @ or at
	];

	for (const pattern of qtyPatterns) {
		const match = input.match(pattern);
		if (match) {
			quantity = parseFloat(match[1].replace(/,/g, ''));
			if (quantity) break;
		}
	}

	// Extract leverage
	let leverage: number | null = null;
	const leverageMatch = input.match(/(\d+)\s*x\s*(?:leverage|lev)/i);
	if (leverageMatch) {
		leverage = parseInt(leverageMatch[1], 10);
	}

	// Extract venue/exchange
	const venue = extractVenue(input) || 'UNKNOWN';

	// Determine asset type
	const assetType = detectAssetType(symbol, input);

	// Extract notes (everything else)
	const notes = input.replace(/\b(long|short|buy|sell|yes|no|stake|unstake)\b/gi, '')
		.replace(new RegExp(symbol, 'gi'), '')
		.replace(/@\s*\$?[\d,]+(?:\.\d+)?(?:k|m)?/gi, '')
		.replace(/at\s*\$?[\d,]+(?:\.\d+)?(?:k|m)?/gi, '')
		.replace(/(?:size|qty|quantity)[:\s]*[\d,]+(?:\.\d+)?/gi, '')
		.replace(/\d+\s*x\s*(?:leverage|lev)/gi, '')
		.replace(/\b(on|via|using)\s+\w+/gi, '')
		.trim();

	const confidence = calculateConfidence(symbol, entryPrice, quantity, direction);

	return {
		symbol,
		direction,
		assetType,
		venue,
		entryPrice,
		quantity,
		leverage,
		notes: notes || '',
		confidence
	};
}

/**
 * Parse verbose format: "Bought 200 shares of TSLA at $250 on NYSE"
 */
function parseVerboseFormat(input: string): ParsedTrade | null {
	const buySellMatch = input.match(/\b(bought|purchased|sold|short|shorting|shorted)\b/i);
	if (!buySellMatch) return null;

	const direction = normalizeDirection(buySellMatch[1]);
	if (!direction) return null;

	// Extract quantity and shares
	let quantity: number | null = null;
	const qtyMatch = input.match(/(\d+(?:,\d+)*(?:\.\d+)?)\s*(?:shares?|units?|contracts?)/i);
	if (qtyMatch) {
		quantity = parseFloat(qtyMatch[1].replace(/,/g, ''));
	}

	// Extract symbol (often after "of" or "on")
	let symbol = '';
	const symbolMatch = input.match(/(?:of|on|for)\s+([A-Z]{1,5})\b/i) || input.match(/\b([A-Z]{2,5})\b/);
	if (symbolMatch) {
		symbol = symbolMatch[1].toUpperCase();
	}

	if (!symbol) return null;

	// Extract price
	let entryPrice: number | null = null;
	const priceMatch = input.match(/(?:at|@|price|for)\s*\$?([\d,]+(?:\.\d+)?)/i);
	if (priceMatch) {
		entryPrice = parseFloat(priceMatch[1].replace(/,/g, ''));
	}

	const venue = extractVenue(input) || 'NYSE';
	const assetType = detectAssetType(symbol, input);

	const notes = input.replace(/\b(bought|purchased|sold|short)\b/gi, '')
		.replace(/\d+\s*(?:shares?|units?)/gi, '')
		.replace(/(?:of|on|for)\s+[A-Z]+\b/gi, '')
		.replace(/@\s*\$?[\d,]+/gi, '')
		.trim();

	const confidence = calculateConfidence(symbol, entryPrice, quantity, direction);

	return {
		symbol,
		direction,
		assetType,
		venue,
		entryPrice,
		quantity,
		leverage: null,
		notes: notes || '',
		confidence: confidence * 0.9 // Slightly lower confidence for verbose format
	};
}

/**
 * Parse short format: "BTC 0.5 @ 45k 10x"
 */
function parseShortFormat(input: string): ParsedTrade | null {
	// Extract symbol (usually first word if uppercase)
	const words = input.split(/\s+/);
	let symbol = '';
	
	for (const word of words) {
		if (word.match(/^[A-Z]{1,5}$/) || word.match(/^(btc|eth|sol|usd|usdc|usdt)$/i)) {
			symbol = word.toUpperCase();
			break;
		}
	}

	if (!symbol) return null;

	// Assume long if no direction specified
	const direction: 'long' | 'short' = input.match(/\b(short|shrt|s)\b/i) ? 'short' : 'long';

	// Extract numbers - first is often quantity, second is price
	const numbers = input.match(/[\d,]+(?:\.\d+)?(?:k|m)?/gi);
	if (!numbers || numbers.length === 0) return null;

	let entryPrice: number | null = null;
	let quantity: number | null = null;

	// Numbers with k/m suffix are usually prices
	for (const numStr of numbers) {
		if (numStr.match(/[km]$/i)) {
			entryPrice = parseNumber(numStr);
		} else {
			const num = parseFloat(numStr.replace(/,/g, ''));
			if (num < 1000 && !quantity) {
				quantity = num;
			} else if (num >= 100 && !entryPrice) {
				entryPrice = num;
			}
		}
	}

	// Extract leverage
	let leverage: number | null = null;
	const levMatch = input.match(/(\d+)x/i);
	if (levMatch) {
		leverage = parseInt(levMatch[1], 10);
	}

	const assetType = detectAssetType(symbol, input);
	const venue = extractVenue(input) || (assetType === 'crypto' ? 'BINANCE' : 'NYSE');

	const confidence = calculateConfidence(symbol, entryPrice, quantity, direction);

	return {
		symbol,
		direction,
		assetType,
		venue,
		entryPrice,
		quantity,
		leverage,
		notes: '',
		confidence: confidence * 0.85 // Lower confidence for short format
	};
}

/**
 * Parse prediction market format: "YES on Polymarket question 'Will X happen?' at 0.65"
 */
function parsePredictionMarket(input: string): ParsedTrade | null {
	if (!input.match(/\b(yes|no)\b/i)) return null;

	const direction = input.match(/\b(yes)\b/i) ? 'yes' : 'no';
	
	// Extract platform
	let platform = 'POLYMARKET';
	if (input.match(/polymarket/i)) platform = 'POLYMARKET';
	else if (input.match(/kalshi/i)) platform = 'KALSHI';
	else if (input.match(/manifold/i)) platform = 'MANIFOLD';

	// Extract symbol/market ID
	let symbol = '';
	const symbolMatch = input.match(/\b([A-Z0-9-]+)\b/);
	if (symbolMatch && symbolMatch[1].length > 3) {
		symbol = symbolMatch[1].toUpperCase();
	} else {
		symbol = 'PRED-' + Date.now().toString().slice(-6);
	}

	// Extract probability/odds (usually between 0 and 1)
	let entryPrice: number | null = null;
	const probMatch = input.match(/\b(0\.\d+|1\.0|1)\b/);
	if (probMatch) {
		entryPrice = parseFloat(probMatch[1]);
	}

	// Extract quantity
	let quantity: number | null = null;
	const qtyMatch = input.match(/(\d+(?:\.\d+)?)\s*(?:shares?|amount)/i);
	if (qtyMatch) {
		quantity = parseFloat(qtyMatch[1]);
	}

	// Extract question
	const questionMatch = input.match(/question[:\s]*['"]([^'"]+)['"]/i) || 
		input.match(/['"]([^'"]+)['"]/);
	const notes = questionMatch ? questionMatch[1] : input.replace(/\b(yes|no|on|at)\b/gi, '').trim();

	const confidence = entryPrice ? 0.8 : 0.6;

	return {
		symbol,
		direction,
		assetType: 'prediction',
		venue: platform,
		entryPrice,
		quantity,
		leverage: null,
		notes,
		confidence
	};
}

/**
 * Normalize direction strings
 */
function normalizeDirection(direction: string): 'long' | 'short' | 'yes' | 'no' | 'stake' | 'unstake' | null {
	const dir = direction.toLowerCase();
	if (dir.match(/^(long|buy|bought|purchased)$/)) return 'long';
	if (dir.match(/^(short|sell|sold|shorted|shorting)$/)) return 'short';
	if (dir.match(/^(yes|y)$/)) return 'yes';
	if (dir.match(/^(no|n)$/)) return 'no';
	if (dir.match(/^(stake|staking|staked)$/)) return 'stake';
	if (dir.match(/^(unstake|unstaking|unstaked)$/)) return 'unstake';
	return null;
}

/**
 * Extract venue/exchange from input
 */
function extractVenue(input: string): string | null {
	const venues: Record<string, string[]> = {
		'NYSE': ['nyse', 'new york'],
		'NASDAQ': ['nasdaq', 'nasd'],
		'BINANCE': ['binance', 'bnb'],
		'COINBASE': ['coinbase', 'cb'],
		'KRAKEN': ['kraken'],
		'POLYMARKET': ['polymarket', 'poly'],
		'KALSHI': ['kalshi'],
		'UNISWAP': ['uniswap', 'uni'],
		'ETHEREUM': ['ethereum', 'eth mainnet', 'mainnet'],
	};

	const lowerInput = input.toLowerCase();
	for (const [venue, keywords] of Object.entries(venues)) {
		if (keywords.some(keyword => lowerInput.includes(keyword))) {
			return venue;
		}
	}

	return null;
}

/**
 * Detect asset type based on symbol and context
 */
function detectAssetType(symbol: string, input: string): 'stock' | 'crypto' | 'prediction' | 'defi' {
	const sym = symbol.toUpperCase();
	const lowerInput = input.toLowerCase();

	// Check for prediction market keywords
	if (lowerInput.match(/\b(polymarket|kalshi|manifold|metaculus|prediction|market|question|odds|probability)\b/)) {
		return 'prediction';
	}

	// Check for DeFi keywords
	if (lowerInput.match(/\b(defi|staking|unstaking|pool|protocol|aave|compound|uniswap|liquidity)\b/)) {
		return 'defi';
	}

	// Known crypto symbols
	const cryptoSymbols = ['BTC', 'ETH', 'SOL', 'USDC', 'USDT', 'BNB', 'ADA', 'DOT', 'LINK', 'MATIC', 'AVAX', 'UNI', 'AAVE'];
	if (cryptoSymbols.includes(sym)) {
		return 'crypto';
	}

	// Known stock symbols (common tickers)
	const stockSymbols = ['AAPL', 'TSLA', 'MSFT', 'GOOGL', 'AMZN', 'NVDA', 'META', 'NFLX'];
	if (stockSymbols.includes(sym)) {
		return 'stock';
	}

	// Heuristics: short symbols are usually stocks, longer are crypto
	if (sym.length <= 4 && sym.match(/^[A-Z]+$/)) {
		return 'stock';
	}

	// Default to crypto if ambiguous
	return 'crypto';
}

/**
 * Parse number with k/m suffixes
 */
function parseNumber(str: string): number | null {
	const normalized = str.replace(/,/g, '').toLowerCase();
	
	if (normalized.endsWith('k')) {
		return parseFloat(normalized.slice(0, -1)) * 1000;
	}
	if (normalized.endsWith('m')) {
		return parseFloat(normalized.slice(0, -1)) * 1000000;
	}
	
	const num = parseFloat(normalized);
	return isNaN(num) ? null : num;
}

/**
 * Calculate confidence score based on extracted data
 */
function calculateConfidence(
	symbol: string | null,
	entryPrice: number | null,
	quantity: number | null,
	direction: string | null
): number {
	let score = 0;

	if (symbol) score += 0.3;
	if (entryPrice) score += 0.3;
	if (quantity) score += 0.2;
	if (direction) score += 0.2;

	// Bonus if we have symbol and at least one other field
	if (symbol && (entryPrice || quantity)) {
		score = Math.min(1.0, score + 0.1);
	}

	return score;
}

