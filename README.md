# Basic Trading Journal

A local-first desktop trading journal application built with Tauri + SvelteKit for fast trade logging, outcome tracking, performance analysis, and chart review capabilities.

## Features

- **🚀 Quick Trade Logging**: Log trades in seconds with minimal fields and chart attachments
- **📊 Performance Analytics**: Analyze performance with instant filters and key metrics
- **📈 Chart Integration**: Attach screenshots and review trades visually
- **💰 Real-time Pricing**: Auto-fetch current prices for quick entry
- **🔒 Local-First**: All data stays local with SQLite storage
- **🎨 Modern UI**: Clean, responsive interface with dark mode

## Development Setup

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+)
- [Rust](https://rustup.rs/)

### Installation

```bash
# Install dependencies
npm install

# Install Tauri CLI (if not already installed)
cargo install tauri-cli

# Run in development mode
npm run dev
```

### Building

```bash
# Build for production
npm run build

# Create executable
npm run tauri build
```

## Project Structure

```
├── src/                    # SvelteKit frontend
│   ├── routes/            # App pages
│   ├── lib/               # Shared components & utilities
│   └── app.html           # HTML template
├── src-tauri/             # Rust backend
│   ├── src/               # Rust source code
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── static/                # Static assets
└── BUILD_PROGRESS.md      # Development tracking
```

## Data Model

- **Local SQLite Database** at `~/TradingJournal/journal.db`
- **Media Storage** at `~/TradingJournal/journal_media/`
- **Encrypted Backup** (optional)

## Development Phases

- [x] **Phase 0**: Project Setup & Scaffolding
- [ ] **Phase 1**: MVP Input & Storage (Week 2-3)
- [ ] **Phase 2**: Price Engine (Week 4-5)
- [ ] **Phase 3**: Analytics & Views (Week 6-8)
- [ ] **Phase 4**: Power-User Features (Week 9-12)
- [ ] **Phase 5**: Integrations (Future)

See [BUILD_PROGRESS.md](./BUILD_PROGRESS.md) for detailed development tracking.

## Contributing

This is a personal project, but feel free to fork and adapt for your own needs.

## License

Private project - All rights reserved.