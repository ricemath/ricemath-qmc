# Notes demand-059a6f362ab8411fa21d13c8cbcfec3d
- Plan: replace .github/workflows/release.yml with the given text; fix 'not published/unreleased' lines in README.md, docs/go.md, go/README.md, go/INSTALL.md, docs/perl.md, perl/README.md; update tests that check old text; run tools/gate.sh.
- Done: release.yml replaced; gate-prerequisites.mjs release checks updated (outside listed scope, needed for gate); 3 doc lines fixed. Next: run node tests, gate.
