# Truex

Truex (`truex-membrane` in `package.json`, version `26.5.25-CONVERGED`) is a TypeScript-over-Rust
operational substrate for receipted, replayable computation. It grew out of a fork of the
unjs `proxyable` library (dynamic JavaScript proxy interception) and now carries a pnpm workspace
of `@truex/*` packages, a Cargo workspace of Rust crates (`crates/truex-kernel*`, `prolog8`,
`miniml-core`, `insa-replaw`, `tps-metrics`), and a citty CLI that runs "doctor" proofs.

The governing idea, stated in `docs/MANIFESTO.md` and the tip's `README.md`, is "NO HUMANS IN RUNTIME
ACTUATION": every operation is the consequence cell
`attempt -> hook -> admission -> mailbox -> receipt -> replay -> accounting -> promotion`, the 8-step
form given in `README.md`. `docs/MANIFESTO.md` spells the chain as a 9-step variant:
attempt -> hook -> projection -> admission/refusal -> durable motion -> receipt -> replay ->
accounting -> promotion. The repository applies Gall's Law strictly: each layer (hash, receipt,
replay, engine, sqlite membrane) must work before the next may exist (`AGENTS.md`, "GALL LAW" and
"CURRENT GALL STACK").

The original `proxyable` proxy-membrane code is still present under `src/` (`src/proxy/create-proxy.js`,
`src/ocel2/index.js`, `src/replay/replay-context.js`, `src/admit/admit-court.ts`) and is the
"membrane" layer of the substrate; `TRUEX-REBRAND-PROXYABLE.md` maps the old names to the new ones.

## Layout

| Path | What it is |
|------|------------|
| `src/` | Proxy membrane: create-proxy, traps, OCEL 2.0 collector, replay, sandbox, transactions, admit court |
| `packages/` | pnpm workspace of TypeScript packages (see `packages/README.md`) |
| `crates/` | Cargo workspace: `truex-kernel`, `truex-kernel-{types,algos,cli,utils,cognition,macros}`, `prolog8`, `miniml-core`, `insa-replaw`, `tps-metrics` |
| `agents/` | `doctor`, `telco`, `wizard` agents used by the CLI |
| `scripts/truex.ts` | citty CLI entry (`pnpm truex ...`) |
| `scripts/observatory/` | Evidence and diagram emitters for the 12h finalization run |
| `docs/` | `MANIFESTO.md`, `api.md`, diataxis docs, gates, reports, vision2030 |
| `.truex/` | Project cell, mission heartbeat and init receipts |
| `receipts/` | Receipt lineage artifacts |

## Getting started

Requirements: Node.js 20+ (CI uses `node-version: 20`), pnpm 9 (`packageManager: pnpm@9.14.2`),
and a Rust toolchain if you want to build the crates. Install with `corepack enable` followed by
`pnpm install` (the `packageManager` field pins the pnpm version).

### Scripts (from `package.json` and `Justfile`)

| Command | What it runs |
|---------|--------------|
| `pnpm build` | `unbuild` |
| `pnpm test` | `vitest run` |
| `pnpm dev` | `vitest dev` (watch) |
| `pnpm lint` | `eslint .` then `prettier -c .` |
| `pnpm test:types` | `tsc --noEmit --skipLibCheck` |
| `pnpm test:full` | `vitest run` plus the three doctor proofs below |
| `pnpm doctor:ecosystem` | `tsx scripts/truex.ts doctor prove ecosystem` |
| `pnpm doctor:mailbox` | `tsx scripts/truex.ts doctor prove mailbox` |
| `pnpm doctor:finalization` | `tsx scripts/truex.ts doctor prove finalization` |
| `pnpm observatory` | `tsx scripts/observatory/index.ts` |
| `just ci` | `just polish` (lint) then `just test-full` |

The `doctor:*` and `observatory` scripts carry a `TSX_DISABLE_CACHE=1` prefix in `package.json`.

The CLI form is `truex <noun> <verb8> [target]` as written in `AGENTS.md` ("CLI CALCULUS");
`<verb8>` is the document's literal spelling and is not defined further there. `scripts/truex.ts`
defines `doctor prove` subcommands for `hash`, `signature`, `receipt`, `replay`, `engine`, `sqlite`,
`membrane` and `membrane-replay`; run one with, for example, `pnpm truex doctor prove receipt`.

### Rust crates

The Cargo workspace is built with the standard cargo commands from the repository root
(`Cargo.toml` lists 11 members). The release profile is `opt-level = "z"`, LTO and
`panic = "abort"`; many kernel test targets are gated behind the `cloud` feature.

## Testing law

`AGENTS.md` requires each primitive to prove both that lawful states converge and that unlawful
states fail (tampering fails, replay divergence fails, rollback succeeds). Tests use seeded entropy
only (`@faker-js/faker`, `fast-check`); `Math.random`, unseeded clocks and network access are
forbidden. Snapshot-driven tests and mocked success paths are not accepted for core primitives.

## Repository status

All facts below are read from the remote tip of `main`, not from any local checkout.
Line counts exclude `vendors/` and are taken with
`git ls-tree -r --name-only <sha> | grep -v '^vendors/' | grep '\.<ext>$' | xargs -I{} git show <sha>:{} | wc -l`.

| Field | Value |
|-------|-------|
| As-of commit | `b4672131d8` (`git rev-parse --verify 'b4672131d8737bb768141cd734890b465bc59f52^{commit}'`) |
| Branch | `main` (remote `https://github.com/seanchatmangpt/truex.git`) |
| Primary language | TypeScript: 304,664 lines in 1,218 `.ts` files; Rust is second at 238,781 lines in 651 `.rs` files |
| Active source lines | 304,664 (`.ts`, command above); 4,492 tracked files in total (`git ls-tree -r --name-only <sha> \| wc -l`) |
| Last commit date | 2026-11-22T11:17:35Z (`git log -1 --format=%cI <sha>`) |
| Status | active |
| Evidence | Tip commit is 16 days before 2026-12-08; 78 commits on `main`, 75 by Sean Chatman and 3 by Cursor Agent / cursor[bot] (`git log --format=%an <sha>`) |

The README at the tip still carried the upstream `proxyable` H1 and npm badges; this rewrite
replaces them with the repository's own name, manifests and entry points. The `LICENSE` file
is the MIT text inherited from upstream; `Cargo.toml` declares `MIT OR Apache-2.0`.
