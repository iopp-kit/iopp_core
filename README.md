# kernel

Multi-protocol **kernel** crate for IOPP: **service**, **integration**, and **transport** layers in one repo.

**Versioning:** Release tags on this repo (for example `v0.3.0`) are the compatibility contract. Protocol kits pin `kernel = { git = "…/kernel.git", tag = "…" }`.

```bash
git clone https://github.com/iopp-kit/kernel.git
```

Shared contracts: interaction axes (`Phase`, `Transmission`, `Initiation`, `who_starts`), client operations, `Store` port + `InMemoryStore`, access and transfer orchestration, blueprint `Failure`, classified errors, recovery, deadline, backoff, and idempotency keys.

This crate imports no carrier or provider-integration stack. Protocol kits map concrete errors via `FailureProjection`; HTTP message mapping remains in the `http` kit (follow-up).

## Placement test

Ask whether the code would change if **timing**, **provider API**, or **network** changed:

| Answer | Layer |
| --- | --- |
| Reliability, bookmarks, inbox/outbox, access lifetime | `service` |
| Vendor verbs, DTO mapping, domain apply | `integration` |
| Bytes on the wire, sockets, discovery names | `transport` |

Providers compose all three in generated `services/` wiring—kits must not import each other (except documented `alac` → `wasapi`).

## Layout

```text
src/
├── error.rs, failure.rs
├── service/         # interaction/directions/{pull_in,…}, store/, access/, …
├── integration/     # client/operation/, mapping/, domain/, crosswalk, file_store
└── transport/       # protocol, deadline, sublayers
```

Legacy crate-root re-exports remain; prefer layered paths for new code.

Transport sublayer vocabulary (`TransportSublayer`, profiles, transport-phase failures): see
`specs/kernel/037-transport-five-sublayers/quickstart.md`.

See `docs/code-layout.md`, `specs/kernel/036-import-clean-kernel/`, and `specs/kernel/037-transport-five-sublayers/`.

## Migration from 0.2.0

- Workspace and kits release at **0.3.0** together.
- `ClassifiedError` unchanged; add `classified.failure(Phase::…)` or `FailureProjection::failure` on kit errors.
- `Direction` / gating remain for provider manifests until transmission + initiation adoption.