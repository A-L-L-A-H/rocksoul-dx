# Release runbook

ROCKSOUL - DX is not a production release until every required gate below has evidence attached to the release candidate. A configured workflow or a successful browser preview is not a native desktop release.

## Current release blockers

- [ ] GitHub Actions runner provisioning: latest observed PR run #62 (run ID 43657862092) ended in `startup_failure` before jobs were created. This is an infrastructure failure, not a test result. Restore repository/organization Actions execution and hosted-runner billing or attach a supported self-hosted runner.
- [ ] Reproducible dependencies: generate and commit `pnpm-lock.yaml` with pnpm 9 and `src-tauri/Cargo.lock` using the Rust toolchain. Do not hand-author or fabricate either lockfile.
- [ ] Green CI: frontend lint, Vitest, Vite production build, Rust tests, and all three native packaging matrix jobs must complete successfully.
- [ ] Native smoke tests: install and launch the generated Windows installer on a clean Windows machine; repeat on macOS and Linux before claiming support for those platforms.
- [ ] Agent safety: verify supported CLI versions, explicit approvals, cancellation/process-tree behavior, and provider sandbox settings on each target OS. A Git worktree is not an OS security sandbox.
- [ ] Distribution: configure Windows signing and macOS signing/notarization credentials where applicable; verify installer metadata, app identity, and upgrade behavior.
- [ ] Release evidence: attach checksums, tested platform/version matrix, known limitations, and user-facing release notes.

## Reproducible local verification

Run from a clean checkout after lockfiles have been generated and committed:

```bash
corepack enable
corepack prepare pnpm@9 --activate
pnpm install --frozen-lockfile
pnpm lint
pnpm test
pnpm build
pnpm icons
cargo test --manifest-path src-tauri/Cargo.toml --locked
pnpm tauri build
```

On Windows, use PowerShell with the Tauri prerequisites installed. On macOS and Linux, use the platform prerequisites documented by Tauri. Record the OS version, toolchain versions, command output, and produced installer filenames for each run.

## Release sequence

1. Restore Actions runner availability; do not treat a startup failure as a passing or failing test suite.
2. Generate lockfiles using the declared toolchains and commit them to the release branch.
3. Run the complete CI matrix and fix all reported failures.
4. Install and launch each platform artifact on a clean machine; test first launch, database initialization, project/issue creation, Git inspection, agent approval, output streaming, cancellation, and app restart persistence.
5. Review security boundaries and confirm no secrets or private user data are emitted in logs.
6. Update version consistently in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`; prepare changelog and checksums.
7. Sign/notarize artifacts where required, create a version tag, and publish only the verified artifacts.

## Release decision

The current state is **NOT RELEASE READY**. Keep the implementation PR open until the CI, lockfile, native smoke-test, and distribution gates above have evidence. Do not merge or tag a production release solely because the source implementation is present.
