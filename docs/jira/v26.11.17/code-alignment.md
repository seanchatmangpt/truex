# code-alignment — truex v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/truex`
- Branch at generation: main
- HEAD: 6ba97bd658bb85f490e201bc2fef122ac41b9337
- Tracked files: 4486
- Tracked docs markdown: 660

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `package.json`
- `Justfile`
- `AGENTS.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 47
- `.chatmangpt`: 1
- `.github`: 2
- `.truex`: 144
- `agents`: 8
- `crates`: 1014
- `docs`: 1333
- `examples`: 91
- `operation2030`: 20
- `packages`: 1604
- `playground`: 9
- `receipts`: 1
- `scratch`: 58
- `scripts`: 45
- `skills`: 38
- `src`: 31
- `test`: 36
- `types`: 1
- `vendors`: 3

## Prior doc waves
- `docs/jira/v26.9.17`
- `docs/jira/v26.9.19`
- `docs/jira/v26.11.16`

## Falsifiers
- Any tracked path above absent at HEAD, or a count differing from `git ls-files`.
- HEAD sha not equal to or an ancestor of the live HEAD.

## Acceptance
```bash
python3 ~/zcode-cli/scripts/docs_v261117.py validate /Users/sac/truex
```
Expected: exit 0 and `PASS`.

## See Also
- `~/zcode-cli/scripts/docs_v261117.py`
