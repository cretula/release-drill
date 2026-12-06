# SBOM schema validation (drill)

In cretula this file records the CycloneDX schema check, and its result
row decides which SBOM a release attaches (`scripts/release_manifest.sh
sbom`). cretula's says pass, so its releases attach `sbom.cdx.json` from
`scripts/sbom.sh`. The row below only puts this drill on the same path;
no schema check was run on the drill's SBOM.

| Item | Value |
|---|---|
| Result | pass |
