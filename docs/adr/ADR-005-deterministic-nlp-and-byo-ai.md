# ADR-005: Deterministic Offline NLP & Optional BYO-AI Provider Layer

- **Status:** Accepted
- **Date:** 2026-12-15

## Context
Natural-language entry must feel as fast and accurate as Fantastical, work **100% offline with zero AI**, handle US/UK/Indian English idioms (`15th Aug`, `half past 4`, `IST`, `next Thu 3pm-4pm on Zoom /Work remind 10m`), and hit **≥ 95% accuracy on a 500+ phrase golden set**. Optional AI must strictly follow BYO-AI (local Ollama/LM Studio or user's own cloud API key).

## Decision
1. **Deterministic Rust NLP Pipeline (`crates/diurn-core/src/nlp/`):** Zero network calls, < 5 ms latency per keystroke. Extracts structured `ParsedIntent` plus byte-span annotations (`TokenSpan`) for live UI highlighting, ambiguity alternatives, and 1-click false-positive dismissal.
2. **Versioned BYO-AI Abstraction (`crates/diurn-core/src/ai/`):** Single `AiProvider` trait supporting Ollama, LM Studio, OpenAI-compatible, OpenAI, Anthropic, Gemini, and OpenRouter. Prompts live in versioned `prompts/nl_fallback_v1.toml` with strict timeouts (8s) and JSON schema validation. Disabled by default; invoked only on explicit user action.
