# UniInstall Architecture

## Overview

```
                 ┌──────────────────────────────────────────┐
  user ────────► │  uniinstall (CLI crate)                  │
                 │  clap · rendering · confirmations        │
                 └───────────────┬───────────▲──────────────┘
                          calls  │           │  events (channel)
                                 ▼           │
                 ┌───────────────────────────┴──────────────┐
                 │  uniinstall-core (library)               │
                 │                                          │
                 │  distro      detection (os-release)      │
                 │  backends    trait PackageManager        │
                 │              ├─ pacman   ├─ aur (paru)   │
                 │              ├─ apt      └─ flatpak      │
                 │  resolver    source selection            │
                 │  ai          trait AiProvider            │
                 │              ├─ ollama                   │
                 │              ├─ openai-compatible        │
                 │              └─ anthropic                │
                 │  safety      AI command validation       │
                 │  executor    execution, sudo, logs       │
                 └──────────────────────────────────────────┘
```

## Principles

1. **The core never prints.** It returns values and emits events. Front-ends
   (CLI now, maybe a TUI later) render them, so switching UI never touches the core.
2. **Orchestrator, not a package manager.** Dependencies are resolved by
   `pacman`, `apt`, etc. UniInstall picks the right tool and delegates.
3. **The AI proposes, the user decides.** Every AI-generated command goes
   through `safety`, then is displayed and confirmed before execution.
4. **Errors:** `thiserror` in the core (typed errors), `anyhow` in the CLI.

## Install flow (v1 target)

```
install <name>
  → distro::detect                  which family?
  → available backends              pacman? paru? flatpak?
  → resolver: search each backend   in configured priority order
      ├─ found     → confirm → executor (sudo if needed)
      └─ not found → ai: generate plan → safety → display → confirm → executor
```

## Progress

| Day | Module | Status |
|-----|--------|--------|
| D1 | workspace, CLI, `distro` | done |
| D2 | `backends` (pacman), `executor` | — |
| D3 | `backends` (apt, aur) | — |
| D4 | `backends` (flatpak), `resolver`, config | — |
| D5 | `ai`, `safety` | — |
| D6 | AI integration, logs, release | — |
