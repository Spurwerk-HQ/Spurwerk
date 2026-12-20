# SHA-256 spike: throwaway control key

> **Doc type:** Historical record — spike material for O-63 on the branch `spike/sha256-ci-tools`, never merged. Last reviewed: 2026-12-20.

`throwaway-openssh-private-key` is an Ed25519 key generated for this spike alone. It was never
added to any account, server or service and grants access to nothing. It is the positive control
for two scanners against this SHA-256 repository: gitleaks in the workflow
`.github/workflows/spike-sha256-ci-tools.yml` and GitHub's secret scanning with generic patterns.
An alert for it is closed as "used in tests".
