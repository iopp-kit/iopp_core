# iopp_core

This repo is the **kernel umbrella**: design-pattern crate at the repo root, with nested kit submodules under `transport/protocol/` and `integration/client/encoding/`.

## Kernel-only development

Clone this repository (not `iopp-kit/project`) and init nested kits here:

```bash
git clone --recurse-submodules https://github.com/iopp-kit/kernel.git
# or, in an existing clone:
git submodule update --init --recursive
```

## Monorepo consumer (`iopp-kit/project`)

If you are inside `packages/kernel` in the project monorepo, **do not** run `git submodule update --init --recursive` here. That duplicates kits that already live at flat paths such as `packages/http`, `packages/mdns`, and `packages/alac`. Edit those sibling directories instead; keep kernel nested paths as gitlinks only (uninitialized).

See [docs/repo-layout.md](../../docs/repo-layout.md) in the project repo.

---

Shared IOPP contracts for every protocol kit: direction, lifecycle gating, protocol identity, classified errors, recovery, deadline, backoff, and idempotency keys.

Core publishes the abstract types. Kits may add a concrete type when the protocol has extra fields: named HTTP timeouts, mDNS browse window, HAP PIN delay, RTP receive window.

This crate imports no carrier or vendor stack. HTTP, HAP, RTP, RTSP, and the other kits map onto these types.

`ErrorKind` is the shared product-action set. Each kit owns a concrete error type (`HapError`, `RtpError`, HTTP `IntegrationError`) that keeps wire codes and parse reasons, then maps onto `ErrorKind` through `ProtocolError`.

## Protocol identity

Each classified failure carries a `Protocol`: name, family (`message` or `flow`), and layer (`session`, `trust`, `carriage`, `os`, `connection`, …). **Direction** is not a layer. Canonical slugs: [docs/protocol-layers.md](../../docs/protocol-layers.md). Products can tell a HAP trust failure from an RTP carriage failure even when both use `integrity`.

## Error kinds

| Kind | Recovery |
| --- | --- |
| `transient`, `timeout` | `retry` |
| `rate_limited`, `busy`, `unavailable` | `wait` |
| `authentication` | `authenticate` |
| `unpaired` | `pair` |
| `integrity` | `rekey` |
| `locked` | `reset` |
| `capacity` | `free_capacity` |
| `validation` | `fix_input` |
| `not_found`, `permanent`, `refused_before_send` | `stop` |

HTTP may emit the message-family subset. Flow kits also emit the distinguished kinds when the product action differs.

## Recovery protocol

`RecoveryMachine` sequences those actions. Core does not sleep or call a carrier. The product executes each `RecoveryAction` and reports the result.

| Failure | Sequence |
| --- | --- |
| `timeout`, `transient` | delay, then `retry` |
| `busy`, `unavailable`, `rate_limited` | delay (`retry_after` when present), then `retry` |
| `unpaired` | `pair`, then `retry` |
| `integrity` | `rekey`, then `retry` |
| `authentication` | `authenticate`, then `retry` |
| `locked` | `reset`, then `retry` |
| `capacity` | `free_capacity`, then `retry` |
| `validation` | `fix_input`, then `retry` |
| stop kinds, attempt cap, elapsed budget, retry-after beyond budget, or grown delay beyond budget | `stop` |

## Deadline and backoff

`Deadline` is a sans-io budget: `remaining(elapsed)` and `expired(elapsed)`. `Backoff` honors `retry_after` when present; otherwise the delay grows by attempt up to a cap. `RecoveryPolicy` uses both.