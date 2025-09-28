export interface TradeLeg {
  id: number;
  trade_id: number;
  side: string; // "buy" | "sell"
  qty: number;
  price: number;
  at: string;
  fees: number;
  created_at: string;
}

export interface TradeWithAsset {
  id: number;
  asset_id: number;
  symbol: string;
  asset_type: string;
  opened_at: string;
  closed_at: string | null;
  direction: string;
  strategy_id: number | null;
  notes: string | null;
  market_type: string;
  created_at: string;
  updated_at: string;
}

export interface TradeWithLegs {
  trade: TradeWithAsset;
  legs: TradeLeg[];
}

export interface TradeMetrics {
  grossPnl: number;
  netPnl: number;
  rMultiple: number | null;
  winRate: number;
  avgWin: number;
  avgLoss: number;
  expectancy: number;
  profitFactor: number;
  maxDrawdown: number;
  sharpeRatio: number;
  totalTrades: number;
  winningTrades: number;
  losingTrades: number;
  avgHoldTime: number; // in hours
}

export interface AssetTypeBreakdown {
  assetType: string;
  trades: number;
  winRate: number;
  netPnl: number;
  avgWin: number;
  avgLoss: number;
  profitFactor: number;
}

export interface WinLossBreakdown {
  byAssetType: AssetTypeBreakdown[];
  byMonth: { month: string; wins: number; losses: number; netPnl: number }[];
  byDirection: { direction: string; wins: number; losses: number; netPnl: number }[];
  winningStreaks: { maxStreak: number; currentStreak: number };
  losingStreaks: { maxStreak: number; currentStreak: number };
}

export interface PredictionMetrics {
  brierScore: number;
  calibrationError: number;
  logScore: number;
  accuracyScore: number;
  totalMarkets: number;
  resolvedMarkets: number;
}

export class MetricsCalculator {
  static calculateTradeMetrics(tradesWithLegs: TradeWithLegs[]): TradeMetrics {
    const closedTrades = tradesWithLegs.filter(t => t.trade.closed_at);
    const totalTrades = closedTrades.length;

    if (totalTrades === 0) {
      return {
        grossPnl: 0,
        netPnl: 0,
        rMultiple: null,
        winRate: 0,
        avgWin: 0,
        avgLoss: 0,
        expectancy: 0,
        profitFactor: 0,
        maxDrawdown: 0,
        sharpeRatio: 0,
        totalTrades: 0,
        winningTrades: 0,
        losingTrades: 0,
        avgHoldTime: 0,
      };
    }

    let totalGrossPnl = 0;
    let totalNetPnl = 0;
    let totalFees = 0;
    let winningTrades = 0;
    let losingTrades = 0;
    let totalWinAmount = 0;
    let totalLossAmount = 0;
    let totalHoldTime = 0;
    const pnlHistory: number[] = [];

    for (const tradeWithLegs of closedTrades) {
      const { trade, legs } = tradeWithLegs;

      // Calculate P&L for this trade
      const { grossPnl, netPnl, fees } = this.calculateTradePnl(trade, legs);

      totalGrossPnl += grossPnl;
      totalNetPnl += netPnl;
      totalFees += fees;
      pnlHistory.push(netPnl);

      if (netPnl > 0) {
        winningTrades++;
        totalWinAmount += netPnl;
      } else if (netPnl < 0) {
        losingTrades++;
        totalLossAmount += Math.abs(netPnl);
      }

      // Calculate hold time
      const openTime = new Date(trade.opened_at).getTime();
      const closeTime = new Date(trade.closed_at!).getTime();
      totalHoldTime += (closeTime - openTime) / (1000 * 60 * 60); // Convert to hours
    }

    const winRate = winningTrades / totalTrades;
    const avgWin = winningTrades > 0 ? totalWinAmount / winningTrades : 0;
    const avgLoss = losingTrades > 0 ? totalLossAmount / losingTrades : 0;
    const expectancy = (winRate * avgWin) - ((1 - winRate) * avgLoss);
    const profitFactor = totalLossAmount > 0 ? totalWinAmount / totalLossAmount : totalWinAmount > 0 ? Infinity : 0;
    const maxDrawdown = this.calculateMaxDrawdown(pnlHistory);
    const sharpeRatio = this.calculateSharpeRatio(pnlHistory);
    const avgHoldTime = totalHoldTime / totalTrades;

    return {
      grossPnl: totalGrossPnl,
      netPnl: totalNetPnl,
      rMultiple: null, // Would need risk plan data
      winRate,
      avgWin,
      avgLoss,
      expectancy,
      profitFactor,
      maxDrawdown,
      sharpeRatio,
      totalTrades,
      winningTrades,
      losingTrades,
      avgHoldTime,
    };
  }

  static calculateTradePnl(trade: TradeWithAsset, legs: TradeLeg[]): { grossPnl: number; netPnl: number; fees: number } {
    let position = 0;
    let totalCost = 0;
    let totalFees = 0;
    let realizedPnl = 0;

    // Sort legs by timestamp
    const sortedLegs = [...legs].sort((a, b) => new Date(a.at).getTime() - new Date(b.at).getTime());

    for (const leg of sortedLegs) {
      const isEntry = leg.side === 'buy';
      const quantity = isEntry ? leg.qty : -leg.qty;
      const cost = leg.qty * leg.price;
      totalFees += leg.fees;

      if (isEntry) {
        // Buying shares
        position += quantity;
        totalCost += cost;
      } else {
        // Selling shares
        if (position > 0) {
          const avgCostPerShare = totalCost / position;
          const sharesBeingSold = Math.min(leg.qty, position);
          const proceedsFromSale = sharesBeingSold * leg.price;
          const costOfSharesSold = sharesBeingSold * avgCostPerShare;

          realizedPnl += proceedsFromSale - costOfSharesSold;
          position -= sharesBeingSold;
          totalCost -= costOfSharesSold;
        }
      }
    }

    const grossPnl = realizedPnl;
    const netPnl = grossPnl - totalFees;

    return { grossPnl, netPnl, fees: totalFees };
  }

  static calculateMaxDrawdown(pnlHistory: number[]): number {
    if (pnlHistory.length === 0) return 0;

    let runningSum = 0;
    let peak = 0;
    let maxDrawdown = 0;

    for (const pnl of pnlHistory) {
      runningSum += pnl;
      if (runningSum > peak) {
        peak = runningSum;
      }
      const drawdown = peak - runningSum;
      if (drawdown > maxDrawdown) {
        maxDrawdown = drawdown;
      }
    }

    return maxDrawdown;
  }

  static calculateSharpeRatio(pnlHistory: number[]): number {
    if (pnlHistory.length < 2) return 0;

    const mean = pnlHistory.reduce((sum, pnl) => sum + pnl, 0) / pnlHistory.length;
    const variance = pnlHistory.reduce((sum, pnl) => sum + Math.pow(pnl - mean, 2), 0) / (pnlHistory.length - 1);
    const stdDev = Math.sqrt(variance);

    return stdDev === 0 ? 0 : mean / stdDev;
  }

  static calculatePredictionMetrics(trades: TradeWithAsset[]): PredictionMetrics {
    const predictionTrades = trades.filter(t => t.market_type === 'prediction' && t.closed_at);
    const totalMarkets = trades.filter(t => t.market_type === 'prediction').length;
    const resolvedMarkets = predictionTrades.length;

    if (resolvedMarkets === 0) {
      return {
        brierScore: 0,
        calibrationError: 0,
        logScore: 0,
        accuracyScore: 0,
        totalMarkets,
        resolvedMarkets: 0,
      };
    }

    // For now, return placeholder values
    // In a real implementation, we'd need the actual predictions and outcomes
    return {
      brierScore: 0.25, // Lower is better, 0-1 scale
      calibrationError: 0.05, // Lower is better
      logScore: -0.3, // Higher is better
      accuracyScore: 0.65, // Higher is better, 0-1 scale
      totalMarkets,
      resolvedMarkets,
    };
  }

  // Utility functions for chart data
  static generateEquityCurve(tradesWithLegs: TradeWithLegs[]): { date: string; equity: number }[] {
    const closedTrades = tradesWithLegs.filter(t => t.trade.closed_at);
    let runningEquity = 0;
    const curve: { date: string; equity: number }[] = [{ date: new Date().toISOString().split('T')[0], equity: 0 }];

    for (const tradeWithLegs of closedTrades) {
      const { trade, legs } = tradeWithLegs;
      const { netPnl } = this.calculateTradePnl(trade, legs);
      runningEquity += netPnl;
      curve.push({
        date: trade.closed_at!.split('T')[0],
        equity: runningEquity,
      });
    }

    return curve.sort((a, b) => new Date(a.date).getTime() - new Date(b.date).getTime());
  }

  static generateRDistribution(tradesWithLegs: TradeWithLegs[]): { range: string; count: number }[] {
    // For now, generate mock R-multiple data
    // In real implementation, would calculate actual R from risk plans
    const ranges = ['-3R+', '-2R to -3R', '-1R to -2R', '-0.5R to -1R', '0 to -0.5R', '0 to 0.5R', '0.5R to 1R', '1R to 2R', '2R to 3R', '3R+'];
    return ranges.map(range => ({
      range,
      count: Math.floor(Math.random() * 10), // Mock data
    }));
  }

  static calculateWinLossBreakdown(tradesWithLegs: TradeWithLegs[]): WinLossBreakdown {
    const closedTrades = tradesWithLegs.filter(t => t.trade.closed_at);

    // Calculate by asset type
    const assetTypeMap = new Map<string, { trades: number; wins: number; winAmount: number; lossAmount: number }>();
    const monthMap = new Map<string, { wins: number; losses: number; netPnl: number }>();
    const directionMap = new Map<string, { wins: number; losses: number; netPnl: number }>();

    let currentWinStreak = 0;
    let currentLossStreak = 0;
    let maxWinStreak = 0;
    let maxLossStreak = 0;
    let lastTradeWasWin = false;

    for (const tradeWithLegs of closedTrades.sort((a, b) =>
      new Date(a.trade.closed_at!).getTime() - new Date(b.trade.closed_at!).getTime()
    )) {
      const { trade, legs } = tradeWithLegs;
      const { netPnl } = this.calculateTradePnl(trade, legs);
      const isWin = netPnl > 0;

      // Asset type breakdown
      const assetType = trade.asset_type;
      if (!assetTypeMap.has(assetType)) {
        assetTypeMap.set(assetType, { trades: 0, wins: 0, winAmount: 0, lossAmount: 0 });
      }
      const assetData = assetTypeMap.get(assetType)!;
      assetData.trades++;
      if (isWin) {
        assetData.wins++;
        assetData.winAmount += netPnl;
      } else {
        assetData.lossAmount += Math.abs(netPnl);
      }

      // Monthly breakdown
      const month = trade.closed_at!.substring(0, 7); // YYYY-MM
      if (!monthMap.has(month)) {
        monthMap.set(month, { wins: 0, losses: 0, netPnl: 0 });
      }
      const monthData = monthMap.get(month)!;
      monthData.netPnl += netPnl;
      if (isWin) {
        monthData.wins++;
      } else {
        monthData.losses++;
      }

      // Direction breakdown
      const direction = trade.direction;
      if (!directionMap.has(direction)) {
        directionMap.set(direction, { wins: 0, losses: 0, netPnl: 0 });
      }
      const directionData = directionMap.get(direction)!;
      directionData.netPnl += netPnl;
      if (isWin) {
        directionData.wins++;
      } else {
        directionData.losses++;
      }

      // Streak tracking
      if (isWin) {
        if (lastTradeWasWin) {
          currentWinStreak++;
        } else {
          currentWinStreak = 1;
          currentLossStreak = 0;
        }
        maxWinStreak = Math.max(maxWinStreak, currentWinStreak);
        lastTradeWasWin = true;
      } else {
        if (!lastTradeWasWin) {
          currentLossStreak++;
        } else {
          currentLossStreak = 1;
          currentWinStreak = 0;
        }
        maxLossStreak = Math.max(maxLossStreak, currentLossStreak);
        lastTradeWasWin = false;
      }
    }

    // Convert maps to arrays
    const byAssetType: AssetTypeBreakdown[] = Array.from(assetTypeMap.entries()).map(([assetType, data]) => ({
      assetType,
      trades: data.trades,
      winRate: data.trades > 0 ? data.wins / data.trades : 0,
      netPnl: data.winAmount - data.lossAmount,
      avgWin: data.wins > 0 ? data.winAmount / data.wins : 0,
      avgLoss: (data.trades - data.wins) > 0 ? data.lossAmount / (data.trades - data.wins) : 0,
      profitFactor: data.lossAmount > 0 ? data.winAmount / data.lossAmount : data.winAmount > 0 ? Infinity : 0
    }));

    const byMonth = Array.from(monthMap.entries()).map(([month, data]) => ({
      month,
      wins: data.wins,
      losses: data.losses,
      netPnl: data.netPnl
    })).sort((a, b) => a.month.localeCompare(b.month));

    const byDirection = Array.from(directionMap.entries()).map(([direction, data]) => ({
      direction,
      wins: data.wins,
      losses: data.losses,
      netPnl: data.netPnl
    }));

    return {
      byAssetType,
      byMonth,
      byDirection,
      winningStreaks: { maxStreak: maxWinStreak, currentStreak: lastTradeWasWin ? currentWinStreak : 0 },
      losingStreaks: { maxStreak: maxLossStreak, currentStreak: !lastTradeWasWin ? currentLossStreak : 0 }
    };
  }
}