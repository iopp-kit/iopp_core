# kernel (Python)

Python tier **1** for IOPP: **service** and **integration** contracts that mirror the Rust
`kernel` crate (`packages/kernel/src/`). Installable import root: `kernel`.

**Layout:** `src/kernel/service/{trigger,interaction,access,store,control}/` and
`src/kernel/integration/client.py` (operation `Protocol`s).

Providers compose **`kernel`** with protocol kits (for example `iopp_http`) in `api/services.py`.
This package does not import protocol kits.

```bash
uv sync --package kernel --extra dev
uv run --package kernel pytest -q
```