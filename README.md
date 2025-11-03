# Trading Journal

A local-first desktop application for tracking trades, analyzing performance, and improving trading discipline. Built with Tauri and SvelteKit for speed, privacy, and cross-platform compatibility.

## Features

- **Quick Trade Entry**: Natural language processing for instant trade logging
- **Real-time Price Integration**: Automatic price fetching from multiple data providers
- **Performance Analytics**: Comprehensive metrics including win rate, expectancy, and profit curves
- **Hyperliquid Integration**: Sync trades directly from your Hyperliquid wallet
- **XP & Leveling System**: Gamified tracking to build consistent trading habits
- **Local-First Architecture**: All data stored locally in SQLite, no cloud dependencies
- **Bloomberg Terminal Theme**: Professional terminal-inspired interface

## Installation

### Prerequisites

- [Node.js](https://nodejs.org/) (v18 or higher)
- [Rust](https://rustup.rs/) (latest stable version)

### Setup

```bash
# Clone the repository
git clone https://github.com/yourusername/trading-journal.git
cd trading-journal

# Install dependencies
npm install

# Run in development mode
npm run tauri dev
```

### Building for Production

```bash
# Build the application
npm run tauri build
```

The compiled application will be available in `src-tauri/target/release/bundle/`.

## Usage

### Quick Add Trade

Press `CMD+N` (or `CTRL+N` on Windows/Linux) to open the quick add modal. Use natural language to log trades:

```
bought 100 AAPL at 150
sold 50 shares of TSLA at 250.50
long BTC/USD at 45000
```

### Analytics Dashboard

Press `CMD+A` to toggle the analytics dashboard. View key metrics including:

- Net P&L and win rate
- Profit over time charts
- Win/loss distribution
- Performance by asset type
- Trading streaks

### Hyperliquid Integration

Navigate to Settings > Hyperliquid Wallet to connect your wallet address. The app will automatically sync your perpetual trades and positions.

## Data Storage

All data is stored locally on your machine:

- **Database**: `~/TradingJournal/journal.db`
- **Screenshots**: `~/TradingJournal/journal_media/`

No data is transmitted to external servers. You have full control and ownership of your trading data.

## Project Structure

```
trading-journal/
├── src/                    # SvelteKit frontend
│   ├── routes/            # Application pages
│   ├── lib/               # Components and utilities
│   └── app.css            # Global styles
├── src-tauri/             # Rust backend
│   ├── src/               # Tauri commands and logic
│   │   ├── main.rs        # Entry point
│   │   ├── database.rs    # Database operations
│   │   └── price_engine.rs # Price fetching
│   └── Cargo.toml         # Rust dependencies
└── static/                # Static assets
```

## Technology Stack

- **Frontend**: SvelteKit, TypeScript, TailwindCSS
- **Backend**: Rust, Tauri
- **Database**: SQLite with sqlx
- **Charts**: Chart.js
- **APIs**: Hyperliquid, CoinGecko, Alpha Vantage

## Contributing

Contributions are welcome. Please open an issue first to discuss proposed changes.

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/improvement`)
3. Commit your changes (`git commit -am 'Add new feature'`)
4. Push to the branch (`git push origin feature/improvement`)
5. Open a Pull Request

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Privacy & Security

This application is designed with privacy as a priority:

- All data processing happens locally
- No telemetry or analytics tracking
- No account creation required
- No cloud storage or syncing
- Open source and auditable

## Support

For issues, questions, or feature requests, please open an issue on GitHub.
