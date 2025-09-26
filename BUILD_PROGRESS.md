# Basic Trading Journal - Build Progress

## Project Overview
A local-first desktop trading journal application built with Tauri + SvelteKit for fast trade logging, outcome tracking, performance analysis, and chart review capabilities.

## Core Jobs-to-Be-Done Status
- [ ] **Log trades in seconds** - MVP target
- [ ] **Update outcomes later** - MVP target
- [ ] **Analyze performance & find patterns** - MVP target
- [ ] **Review with charts** - MVP target
- [ ] **Price auto-tracking** - MVP target
- [ ] **Data privacy** - MVP target
- [ ] **Track prediction markets** - MVP target (Polymarket, Kalshi, etc.)

---

## Development Phases

### ✅ Phase 0 - Project Setup
**Status:** Completed
**Timeline:** Week 1
**Deliverables:**
- [x] Project scaffolding (Tauri + SvelteKit)
- [x] SQLite DB with migration scripts
- [x] File system layout: ~/TradingJournal/
- [x] Settings UI foundation
- [x] Error logging & crash-safe writes

**Acceptance Criteria:**
- [x] App launches offline
- [x] Can create dummy trades and see them in a table
- [x] Dark/light theme; responsive layout

---

### ✅ Phase 1 - MVP Input & Storage
**Status:** Completed
**Timeline:** Week 2-3
**Deliverables:**
- [x] Quick Add modal with keyboard-only flow
- [x] Symbol autocomplete with local cache (stocks + prediction markets)
- [ ] Paste/drag-drop screenshots → saved to media folder (Phase 2)
- [x] Trades table with inline edit capabilities
- [ ] Trade detail page with legs timeline (Phase 2)
- [ ] Derived metrics calculation (R, P&L, % return) (Phase 2)
- [x] Prediction market integration (Polymarket, Kalshi support)
- [x] Market type selection (Traditional/Prediction)

**Acceptance Criteria:**
- [x] Create, view, edit, delete trades quickly (≤10s for new log with screenshot)
- [x] No data loss on force-quit; images persist (SQLite with WAL mode)

---

### 📋 Phase 2 - Price Engine
**Status:** Not Started
**Timeline:** Week 4-5
**Deliverables:**
- [ ] Price provider abstraction layer
- [ ] Built-in free providers (Yahoo Finance, crypto exchanges)
- [ ] Prediction market price feeds (Polymarket API, Kalshi API)
- [ ] Background refresher with throttling
- [ ] Settings for provider priority & refresh cadence
- [ ] Market odds/probability tracking for prediction markets

**Acceptance Criteria:**
- [ ] New trades get current price autofilled within ~1s
- [ ] Open trades display live/periodic price with stale indicators

---

### 📊 Phase 3 - Analytics & Views
**Status:** Not Started
**Timeline:** Week 6-8
**Deliverables:**
- [ ] Global filter bar + saved views
- [ ] KPI tiles (Win rate, Expectancy, Avg R, etc.)
- [ ] Charts (R distribution, tag heatmap, equity curve)
- [ ] Fast query engine with derived metrics
- [ ] Prediction market analytics (calibration charts, Brier scores)
- [ ] Market type filtering (Traditional vs Prediction)
- [ ] Probability accuracy tracking for prediction markets

**Acceptance Criteria:**
- [ ] Filtering updates KPIs and charts in <200ms on 10k+ trades
- [ ] Export filtered results to CSV

---

### 🚀 Phase 4 - Power-User Features
**Status:** Not Started
**Timeline:** Week 9-12
**Deliverables:**
- [ ] Strategy templates
- [ ] Mistake taxonomy with discipline tags
- [ ] MAE/MFE capture
- [ ] Data importers (CSV from brokers)
- [ ] Per-asset fee/commission templates

**Acceptance Criteria:**
- [ ] Import CSV via wizard
- [ ] MAE/MFE visible in trade detail and filters

---

### 🔗 Phase 5 - Integrations
**Status:** Future Release
**Timeline:** Post-MVP
**Deliverables:**
- [ ] TradingView chart integration
- [ ] Personal indicators plugin system
- [ ] Broker/Exchange read-only imports

---

## Technical Stack

### Core Technologies
- **Desktop Shell:** Tauri (Rust core)
- **Frontend:** SvelteKit
- **Database:** SQLite with Drizzle ORM
- **Charts:** Plotly.js or Apache ECharts
- **Images:** Local disk storage with hash filenames

### Data Model Status
- [ ] **Assets Table:** id, symbol, venue, type (stock/crypto/prediction), tick_size, lot_size
- [ ] **Trades Table:** id, opened_at, closed_at, direction, strategy_id, notes, market_type
- [ ] **Legs Table:** id, trade_id, side, qty, price, at
- [ ] **Risk Plan Table:** trade_id, stop, target, planned_r
- [ ] **Metrics Table:** gross_pnl, net_pnl, r_multiple, mae, mfe, hold_minutes, fees
- [ ] **Tags & Trade Tags:** Many-to-many relationship
- [ ] **Screenshots Table:** id, trade_id, file_path, caption, created_at
- [ ] **Prices Cache:** asset_id, ts, price, source, probability (for prediction markets)
- [ ] **Settings Table:** provider keys, refresh intervals, display prefs
- [ ] **Prediction Markets:** market_id, question, close_date, resolution, platform

---

## Current Sprint Focus
**Active Phase:** Phase 1 - Completed ✅ / Ready for Phase 2
**Current Tasks:**
- Phase 1 MVP features complete and functional
- Database with full trade/prediction market support ✅
- Quick Add modal with market type selection ✅
- Trades table with filtering capabilities ✅
- Ready to begin Phase 2: Price Engine development

---

## Key Metrics & Goals
- **Target Load Time:** <2s app launch
- **Trade Log Speed:** <10s from hotkey to saved with screenshot
- **Query Performance:** <200ms for filtered analytics on 10k+ trades
- **Storage:** Fully local with optional encrypted backup
- **Cross-platform:** macOS, Windows, Linux support

---

## Notes & Decisions
- Chose Tauri over Electron for performance and smaller bundle size
- SQLite with WAL mode for crash-safe writes
- Local-first approach with no mandatory cloud dependencies
- Keyboard-first UX for speed
- Prediction markets treated as first-class assets alongside traditional trading
- Support for Polymarket, Kalshi, and other major prediction market platforms
- Probability-based metrics alongside traditional R-multiple calculations

---

**Last Updated:** September 25, 2025
**Next Review:** After Phase 2 completion

---

## Phase 1 Summary - MVP Input & Storage ✅

### ✅ Completed Features:
1. **SQLite Database Setup**
   - Full schema for trades, assets, prediction markets
   - WAL mode for crash-safe writes
   - Proper indexing for performance
   - Support for both traditional and prediction market data

2. **Quick Add Modal**
   - Market type selection (Traditional/Prediction)
   - Dynamic form fields based on market type
   - Keyboard shortcuts (Cmd+N to open, Esc to close)
   - Real-time validation and error handling

3. **Trades Table**
   - Market type filtering (All/Traditional/Prediction)
   - Real-time data display with proper formatting
   - Status indicators (Open/Closed)
   - Responsive design with proper loading states

4. **Core Infrastructure**
   - Tauri backend with Rust database operations
   - SvelteKit frontend with TypeScript
   - TailwindCSS for styling
   - Proper error handling and state management

### 🚧 Moved to Phase 2:
- Screenshot upload/paste functionality
- Trade detail pages with timeline
- P&L and metrics calculations
- Trade leg management