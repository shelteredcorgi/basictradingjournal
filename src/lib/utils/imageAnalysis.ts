/**
 * Image Analysis for TradingView Charts
 * Detects green arrows and extracts entry positions from chart images
 */

export interface ArrowDetectionResult {
	found: boolean;
	position?: { x: number; y: number };
	confidence: number; // 0-1
}

export interface PriceExtractionResult {
	found: boolean;
	price?: number;
	confidence: number; // 0-1
}

export interface ChartAnalysisResult {
	arrow: ArrowDetectionResult;
	price: PriceExtractionResult;
}

/**
 * Main analysis function - detects green arrow and extracts entry price
 */
export async function analyzeChartImage(imageFile: File): Promise<ChartAnalysisResult> {
	return new Promise((resolve) => {
		const img = new Image();
		const reader = new FileReader();

		reader.onload = (e) => {
			const dataUrl = e.target?.result as string;
			img.src = dataUrl;

			img.onload = () => {
				const arrowResult = detectGreenArrow(img);
				const priceResult = extractPriceFromArrow(img, arrowResult);

				resolve({
					arrow: arrowResult,
					price: priceResult
				});
			};

			img.onerror = () => {
				resolve({
					arrow: { found: false, confidence: 0 },
					price: { found: false, confidence: 0 }
				});
			};
		};

		reader.readAsDataURL(imageFile);
	});
}

/**
 * Detect green arrow in image using color and shape detection
 */
function detectGreenArrow(img: HTMLImageElement): ArrowDetectionResult {
	const canvas = document.createElement('canvas');
	const ctx = canvas.getContext('2d');
	if (!ctx) {
		return { found: false, confidence: 0 };
	}

	canvas.width = img.width;
	canvas.height = img.height;
	ctx.drawImage(img, 0, 0);

	const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
	const pixels = imageData.data;

	// Define green color ranges for TradingView arrows
	// TradingView typically uses bright green (#00FF00, #00CC00, etc.)
	const greenRanges = [
		// Pure green
		{ r: [0, 50], g: [200, 255], b: [0, 50] },
		// Light green
		{ r: [0, 100], g: [180, 255], b: [0, 100] },
		// Chart green variations
		{ r: [0, 80], g: [150, 255], b: [0, 80] }
	];

	// Find all green pixels
	const greenPixels: { x: number; y: number }[] = [];
	
	for (let i = 0; i < pixels.length; i += 4) {
		const r = pixels[i];
		const g = pixels[i + 1];
		const b = pixels[i + 2];
		// const a = pixels[i + 3];

		const x = (i / 4) % canvas.width;
		const y = Math.floor((i / 4) / canvas.width);

		// Check if pixel matches green range
		for (const range of greenRanges) {
			if (
				r >= range.r[0] && r <= range.r[1] &&
				g >= range.g[0] && g <= range.g[1] &&
				b >= range.b[0] && b <= range.b[1]
			) {
				greenPixels.push({ x, y });
				break;
			}
		}
	}

	if (greenPixels.length < 10) {
		// Not enough green pixels to be an arrow
		return { found: false, confidence: 0 };
	}

	// Find clusters of green pixels (arrow shapes)
	const clusters = findClusters(greenPixels, 20); // 20 pixel radius for clustering

	if (clusters.length === 0) {
		return { found: false, confidence: 0 };
	}

	// Find the largest cluster (likely the arrow)
	const largestCluster = clusters.reduce((max, cluster) => 
		cluster.length > max.length ? cluster : max
	);

	// Calculate centroid of the cluster
	const centroid = calculateCentroid(largestCluster);

	// Check if cluster shape resembles an arrow (triangle pattern)
	const arrowConfidence = checkArrowShape(largestCluster, centroid);

	if (arrowConfidence < 0.3) {
		return { found: false, confidence: arrowConfidence };
	}

	// TradingView arrows are typically at the bottom of the chart (entry points)
	// Filter by Y position (bottom 30% of image)
	const isInEntryZone = centroid.y > canvas.height * 0.7;
	const positionConfidence = isInEntryZone ? 0.8 : 0.5;

	const finalConfidence = (arrowConfidence + positionConfidence) / 2;

	return {
		found: finalConfidence > 0.4,
		position: centroid,
		confidence: finalConfidence
	};
}

/**
 * Extract price from chart based on arrow position
 */
function extractPriceFromArrow(img: HTMLImageElement, arrowResult: ArrowDetectionResult): PriceExtractionResult {
	if (!arrowResult.found || !arrowResult.position) {
		return { found: false, confidence: 0 };
	}

	const canvas = document.createElement('canvas');
	const ctx = canvas.getContext('2d');
	if (!ctx) {
		return { found: false, confidence: 0 };
	}

	canvas.width = img.width;
	canvas.height = img.height;
	ctx.drawImage(img, 0, 0);

	// Strategy 1: Try to read price label near arrow
	// TradingView often shows price labels on the right side or near the arrow
	const priceLabelResult = extractPriceFromLabels(canvas, arrowResult.position);
	if (priceLabelResult.found) {
		return priceLabelResult;
	}

	// Strategy 2: Calculate price from Y position and chart axes
	// This requires detecting the price axis labels
	const axisPriceResult = extractPriceFromAxis(canvas, arrowResult.position);
	if (axisPriceResult.found) {
		return axisPriceResult;
	}

	return { found: false, confidence: 0 };
}

/**
 * Extract price from text labels near arrow
 * Uses simple OCR-like approach (looks for number patterns)
 */
function extractPriceFromLabels(canvas: HTMLCanvasElement, arrowPos: { x: number; y: number }): PriceExtractionResult {
	const ctx = canvas.getContext('2d');
	if (!ctx) return { found: false, confidence: 0 };

	// Search around arrow for price-like text (numbers with decimals)
	// TradingView price labels are usually on the right side or above/below arrow
	const searchRadius = 100;
	const searchX = Math.max(0, Math.min(canvas.width - 1, arrowPos.x + 20));
	const searchY = Math.max(0, Math.min(canvas.height - 1, arrowPos.y - 50));

	// Sample a region around the arrow
	const sampleWidth = Math.min(150, canvas.width - searchX);
	const sampleHeight = Math.min(100, searchY);

	if (sampleWidth <= 0 || sampleHeight <= 0) {
		return { found: false, confidence: 0 };
	}

	// This is a simplified approach - in production, you'd use OCR
	// For now, we'll use pattern matching on bright text pixels
	// TradingView uses white/light text on dark backgrounds

	// This is a placeholder - full OCR would require a library like Tesseract
	// For MVP, we'll return low confidence and let user manually enter
	return { found: false, confidence: 0 };
}

/**
 * Extract price by mapping Y position to price axis
 * Requires detecting min/max prices from axis labels
 */
function extractPriceFromAxis(canvas: HTMLCanvasElement, arrowPos: { x: number; y: number }): PriceExtractionResult {
	// This requires detecting the price axis labels
	// TradingView charts typically have price labels on the Y-axis (left or right)
	
	// Simplified approach: assume linear price scale from bottom to top
	// This won't work for log scales, but is a starting point
	
	// For MVP, this is complex and requires OCR
	// Return low confidence - user should manually enter price
	return { found: false, confidence: 0 };
}

/**
 * Cluster nearby pixels together
 */
function findClusters(pixels: { x: number; y: number }[], radius: number): { x: number; y: number }[][] {
	const clusters: { x: number; y: number }[][] = [];
	const processed = new Set<string>();

	for (const pixel of pixels) {
		const key = `${pixel.x},${pixel.y}`;
		if (processed.has(key)) continue;

		const cluster: { x: number; y: number }[] = [];
		const queue = [pixel];

		while (queue.length > 0) {
			const current = queue.shift()!;
			const currentKey = `${current.x},${current.y}`;

			if (processed.has(currentKey)) continue;
			processed.add(currentKey);
			cluster.push(current);

			// Find nearby pixels
			for (const other of pixels) {
				const otherKey = `${other.x},${other.y}`;
				if (processed.has(otherKey)) continue;

				const distance = Math.sqrt(
					Math.pow(current.x - other.x, 2) + 
					Math.pow(current.y - other.y, 2)
				);

				if (distance <= radius) {
					queue.push(other);
				}
			}
		}

		if (cluster.length >= 5) { // Minimum cluster size
			clusters.push(cluster);
		}
	}

	return clusters;
}

/**
 * Calculate centroid of a cluster
 */
function calculateCentroid(cluster: { x: number; y: number }[]): { x: number; y: number } {
	const sumX = cluster.reduce((sum, p) => sum + p.x, 0);
	const sumY = cluster.reduce((sum, p) => sum + p.y, 0);
	
	return {
		x: Math.round(sumX / cluster.length),
		y: Math.round(sumY / cluster.length)
	};
}

/**
 * Check if cluster shape resembles an arrow (triangle/pointing shape)
 */
function checkArrowShape(cluster: { x: number; y: number }[], centroid: { x: number; y: number }): number {
	if (cluster.length < 10) return 0;

	// Simple heuristic: arrows typically have:
	// 1. A pointed top (one pixel higher than most)
	// 2. Wider base
	// 3. Triangular distribution

	// Find top-most and bottom-most points
	const sortedY = cluster.map(p => p.y).sort((a, b) => a - b);
	const topY = sortedY[0];
	const bottomY = sortedY[sortedY.length - 1];
	const height = bottomY - topY;

	if (height < 5) return 0; // Too small

	// Count pixels at different Y levels
	const levelCounts: number[] = [];
	for (let y = topY; y <= bottomY; y++) {
		const count = cluster.filter(p => p.y === y).length;
		levelCounts.push(count);
	}

	// Arrow shape: fewer pixels at top, more at bottom
	const topCount = levelCounts.slice(0, Math.floor(levelCounts.length / 3)).reduce((a, b) => a + b, 0);
	const bottomCount = levelCounts.slice(-Math.floor(levelCounts.length / 3)).reduce((a, b) => a + b, 0);

	if (bottomCount > topCount * 1.5) {
		// Has arrow-like shape (wider at bottom)
		return Math.min(0.8, 0.4 + (bottomCount / topCount) * 0.2);
	}

	return 0.3; // Low confidence - might be an arrow but shape isn't clear
}

