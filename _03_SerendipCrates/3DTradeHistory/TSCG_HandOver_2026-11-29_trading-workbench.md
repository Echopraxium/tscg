# HandOver — 2026-11-29 — Trading experimentation workbench (prototype scoping)

> Session state observed at HEAD `11cc60c` (2026-11-28) — re-verify with `git show HEAD` before relying on any framework fact. Load `head-over-memory` + `tscg-instance-pipeline` to resume.

## Positioning (decided by Michel)
- Product = an **experimentation workbench** (design, backtest, *invalidate* strategies) — sell the tool, **not signals**.
- Rationale: selling signals = selling the "claim", not the shovel (credibility problem, EU regulatory exposure — MiFID II / MAR investment recommendations, to check with a lawyer — and signal decay when widely followed).
- Selling pitch: an honest backtester (fees, slippage, multi-timeframe validation, overfitting guards).
- Goal now: **prototype**; a viability study later ("MVS" — to confirm whether this means Beer's Viable System Model; `instances/systemic-frameworks/Vsm` exists).

## Market / regulatory context (Belgian resident)
- FSMA regulation (2016) bans distribution to Belgian consumers of OTC derivatives with leverage (CFD, rolling spot forex), binary options, < 1 h contracts. Michel does **not** want leverage.
- Unleveraged options: real FX conversion (e.g. Interactive Brokers IdealPro, 25 kUSD min, odd lots 1–2 bp worse), stocks (TOB per transaction; 10 % capital-gains tax since 2026-01-01; risk of 33 % "speculative" requalification for frequent trading), crypto spot on MiCA-licensed venues (Kraken has the deepest spot book; Binance excluded — distrusted, not licensed for BE).
- No broker needed for the prototype: free data + local simulation.

## Architecture decisions
- The bot is a **deterministic node graph**, serialized as JSON = the editor file **and** the genome for genetic algorithms (level 1: evolve parameters of a fixed graph; level 2: genetic programming on structure).
- **Local AI agents stay at the periphery, never in the decision loop** (look-ahead leakage from LLM training data, non-determinism, latency): Auditor (overfitting review of walk-forward reports — evaluation outside the model), Watcher ("moves"/news → timestamped events as data), Translator (evolved bot ↔ M0 instance).
- Engine: bar-by-bar, closed bars only, no look-ahead; Ichimoku Chikou in leak-free form (compare close vs close[-26]); higher timeframes deliver only the last **closed** bar; FX daily close 17:00 New York.
- Money management: risk 0.2 %–1 % of capital per trade; stop = k × ATR; size = risk / stop distance.
- Overfitting guards: fitness net of costs, complexity penalty (counts indicators), walk-forward, untouched final "vault" period, shuffled-price null test, multi-timeframe robustness with criterion fixed **in advance**.

## Prototype v0 scope
- Data: Kraken BTC/EUR OHLCVT or Dukascopy EUR/USD (CSV), H1. Library candidates: `dukascopy-node`, CCXT, `trading-signals` (incremental indicators).
- Nodes: Source → Resampler → EMA / RSI / ATR / Ichimoku (macro-node) → Threshold/Cross → Execution (fees + slippage + ATR sizing) → Results (equity curve, max drawdown, total costs) + multi-timeframe robustness report.
- Node editor candidates: Rete.js, LiteGraph.js, Drawflow.
- Delivery: Michel creates an empty repo; code delivered as `git am` patches.

## TSCG candidates (Step 1 only — nothing modeled, nothing committed)
- 🟢 Poclet **FrictionalTrade** — Signal, Threshold, Trigger, Dissipation (fees/slippage), Constraint (risk budget), Trade-off.
- 🟢 Poclet **EvolvedStrategy** — Duplication, Adaptation, Agent, Observer; analogy with `docs/CoreHypotheses/OntologicalOverfitting.md`.
- 🟢 Poclet **Ichimoku** candidate — three memories at three time scales + projection; Kijun read as Balance (to discuss in duo).
- 🟣 Case Study — one documented manipulation pattern (e.g. a short squeeze or spoofing), role level.
- Probable gap: market microstructure (order book, spread, slippage, liquidity) absent from `M1_Economics` — candidates must go through `tscg-m2-candidate-filter`; prefer M1 over M2.
- Idea to discuss: type the editor's node palette by M2 concepts so the GA only generates grammar-valid graphs.
- M2 formulas quoted in session were read at HEAD `11cc60c` — re-read before use.

## Next step
Scaffold the Electron prototype (CSV loader, cost-model engine, first indicators) once the repo exists; pick the first poclet (recommended: FrictionalTrade).
