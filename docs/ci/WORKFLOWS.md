# Workflow inventory

| Workflow | Trigger | Purpose | Cache |
|---|---|---|---|
| `ci-guard.yml` | PR to `main` or push to `main` | Validate JSON schemas and verbatim Charter; check `deny.toml` policy shape; run schema-level contract tests; unit test ownership/content/ELF guards (including a compiled 16 KiB APK fixture); enforce path ownership on PR | None: no product package manager/build system exists yet |

The check intentionally does not claim to build Rust or Android. Add separate filtered workflows only after their toolchain, lockfile and project files exist. The sole action is pinned to `actions/checkout` v4.2.2 commit `11bd71901bbe5b1630ceea73d27597364c9af683`, verified against the upstream tag with `git ls-remote` and GitHub API. No action cache is configured. Actionlint v1.7.12 metadata was verified, but its release asset could not be downloaded in this sandbox; PyYAML parses the workflow instead.
