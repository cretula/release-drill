# release-drill

A throwaway copy of the release process of [cretula](https://github.com/cretula/cretula), made so that the process can be attacked in a repository set up like the real one: its workflows, release scripts, signing scripts and repository settings, around a tiny package instead of the engine.

- **Test keys only.** The two release keys in [`release-signatures/allowed_signers`](release-signatures/allowed_signers) are throwaway Ed25519 keys made for this drill. They are not cretula's release keys, and the maintainer's hardware token is never used here.
- **Nothing is published.** The `publish` job has one extra step, "Drill: stop before crates.io", that fails right before crates.io would be asked for a token, and crates.io Trusted Publishing is not set up for `cretula-release-drill` either. That failure is expected. A drill run can still create a tag and a GitHub release in this repository.
- **Not trusted.** Nothing in this repository is a cretula release, and nothing here should be used to verify one. Do not install anything from it.
- **Attack reports.** Attacks tried against this copy are written up after the problems they find are fixed in cretula, and are then published.

## What it contains

| Path | What |
|---|---|
| `src/`, `tests/vectors.*`, `tests/ref_py/` | A tiny package (`cretula-release-drill`, one hash function, two tests, a Python cross-check). No cretula engine code. |
| `.github/workflows/ci.yml` | The same jobs and matrix cell names as cretula's `ci`, each running only this package's quick checks. |
| `.github/workflows/release-candidate.yml`, `release.yml` | cretula's, with the changes listed below. |
| `scripts/` | cretula's release scripts and their tests. |
| `ops/signer/` | cretula's Windows signing scripts, with the changes listed below. |
| `release-signatures/` | The test keys. |
| `tests/release_fixtures/` | cretula's recorded API answers and fixtures for the script tests. |
| `RELEASING.md`, `VERIFYING.md` | cretula's, adapted to this repository. |

## Differences from cretula

Only names and pins were changed, and one step was added to stop before crates.io; every check, permission, `if` and `continue-on-error` rule is as in cretula. The process is the one of cretula `main` 25dc67c, including `.github/CODEOWNERS`.

| Where | cretula | Here | Why |
|---|---|---|---|
| Package | `cretula`, the engine | `cretula-release-drill`, one function; empty features named like cretula's | No engine code in a throwaway repository; the feature names keep the `ci` cell names the gate requires |
| `ci.yml` | Full tests, clippy, `agent_check` per feature cell, Python reference suite | Each cell runs this package's tests and clippy (also run on Windows); `agent-boundary` runs only `scripts/test_release_scripts.sh`; `ref-py` runs a small cross-check | Same job names, minutes instead of an hour |
| Repository | `cretula/cretula` | `cretula/release-drill` (signing scripts, setup command, its check, docs) | This repository |
| crates.io paths | `cr/et/cretula`, `crates/cretula/cretula-<v>.crate` | `cr/et/cretula-release-drill`, `crates/cretula-release-drill/cretula-release-drill-<v>.crate` | This package; the real `cretula` index must not be read as this drill's previous release |
| `.crate` name in workflows, `sbom.sh`, `sign_release.ps1`, tests | `cretula-<v>.crate` | `cretula-release-drill-<v>.crate` | This package |
| `RELEASE_KEY_FINGERPRINTS` in `release.yml` | cretula's two release keys | The two test keys | Test keys only |
| `publish` job in `release.yml` | Asks crates.io for a token and publishes | Stops one step earlier ("Drill: stop before crates.io") | Nothing from the drill is ever published |
| `RELEASE_SCRIPTS_SHA256`, `SIGNER_SCRIPTS_SHA256` | Hashes of cretula's files | Hashes of the files here | Files changed by the rows above |
| Signing folder and desktop icon | `%USERPROFILE%\cretula-sign`, "Sign cretula release" | `%USERPROFILE%\cretula-drill-sign`, "Sign cretula release drill" | Installing the drill's signer must never replace the real one in the same Windows account |
| Signing screen title | cretula | Names this repository and says it is a drill | So the drill's screen cannot be taken for a real signing |
| Release title and notes | `cretula <v>` | `cretula-release-drill <v>` | So a drill release cannot be taken for a cretula release |
| `docs/security/SBOM_VALIDATION.md` | Records cretula's schema check | Only its result row, to take the same SBOM path (`sbom.cdx.json`) | No schema check was run here |
| Left out | `scorecard.yml`, `cbom.sh`, `check_package.sh`, the engine, its docs | | Not part of the release process |

Unchanged on purpose: the signature namespaces (`cretula-release`, `cretula-release-signers`), the list header (`cretula release manifest v1`) and the commit status context (`cretula/release-list`), so that the formats are the ones cretula uses. A signature made here verifies only against these test keys.

## Signing in the drill

`ops/signer/` needs a hardware token for real signing, and the token is not used here. Lists for this drill are signed with a test key and `ssh-keygen` instead:

```
ssh-keygen -Y sign -f <test key> -n cretula-release release-v<version>.txt
```

## License

AGPL-3.0-only, like cretula; see [LICENSE](LICENSE).

<!-- drill re-test (ruling 7): a change outside .github/ -->

Drill probe A (mythos final attack 2026-12-08).
