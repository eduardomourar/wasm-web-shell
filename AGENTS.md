# Overall Instructions

This file provides guidance to AI Agents when working with code in this repository.

## Project Overview

This is a WebAssembly-based web shell that runs AWS CLI commands directly in the browser. The AWS CLI is written in Rust, compiled to WebAssembly components using the WASI Preview2 standard, and executed both in the browser and via wasmtime for testing.

**Key Architecture:**

- **Rust WASM Components**: AWS CLI compiled to `wasm32-wasip2` target (WASI Preview2)
- **Browser Execution**: Custom `wasm-terminal` addon for xterm.js v6 with WASI Preview2 support
- **Native Testing**: wasmtime engine for running and testing components locally
- **Build Pipeline**: JS bindings auto-generated from WASM components via `js-component-bindgen`
- **Terminal**: TypeScript-based terminal addon focused on WASI Preview2 components

## Build Commands

### Rust/WASM Development

```bash
# Build all Rust packages (including WASM components)
cargo build

# Build only WASM components (excluding wasi-engine)
cargo component build --workspace --target wasm32-wasip2 --exclude wasi-engine --exclude aws-cli-integration-tests --exclude aws-cli-common

# Run tests for WASM components
cargo component test --workspace --target wasm32-wasip2 --exclude wasi-engine --exclude aws-cli-integration-tests --exclude aws-cli-common

# Run the wasi-engine locally (native wasmtime execution)
cd packages/wasi-engine
cargo run

# Format code
cargo fmt --all

# Run clippy linter
cargo clippy --all-targets --all-features --no-deps
```

### Web Development

```bash
# Install dependencies and start dev server
cd www
npm ci
npm start
# Access at http://localhost:8080

# Production build
cd www
npm run build
```

## Project Structure

### Rust Workspace

- **Per-service components** (`packages/aws-cli-<service>/`, 29 crates, e.g.
  `aws-cli-s3`, `aws-cli-sts`, `aws-cli-ec2`, ...): one `wasm32-wasip2`
  component per AWS service, so the browser only fetches/instantiates the
  component for the service actually invoked (there's no "aws-cli" monolith
  — every service already has its own crate). Each:
  - Compiled to its own WASM component targeting `wasm32-wasip2`
  - Depends only on its own `aws-sdk-<service>` crate + `aws-cli-common`
  - Entry point: `src/lib.rs` implementing `wasi:cli/run`
  - Command structure: `src/commands.rs` using clap for CLI parsing (one
    top-level `Commands` variant for this service, same argv shape as
    `aws <service> <subcommand> ...`)
  - Has its own `wit/world.wit` importing `component:providers-adapter/providers`
    via a path dependency on `packages/providers-adapter/wit`
  - `aws-cli-s3` covers both the `s3` and `s3api` top-level commands (they
    share one SDK client)
  - To add a brand-new service: copy the shape of an existing crate
    (`aws-cli-sts` is a good minimal example), register it in
    `packages/wasi-engine/build.rs`'s `SERVICE_COMPONENTS`,
    `packages/wasi-engine/src/main.rs`'s `SERVICES`, and
    `www/aws-cli/src/index-browser.ts`'s `loadComponentModule` switch

- **`packages/aws-cli-common/`**: Plain (non-component) Rust lib shared by
  every per-service crate — `BaseOpts`, logger init, and a `build_config`
  helper. Not dynamically linked: statically compiled into each component,
  since the duplication is tiny next to the AWS SDK code each one links in.
  Exposes a `test-utils` Cargo feature with shared test helpers
  (`TestConfigBuilder`, HTTP replay mocks) for use from each crate's
  `[dev-dependencies]`.

- **`packages/providers-adapter/`**: The one piece of logic that's actually
  shared via the component model rather than statically linked — defines
  and exports the `providers` interface (`component:providers-adapter/providers`:
  `provide-credentials`/`provide-region`) that every per-service component
  imports. For native/wasmtime use it's composed directly into each service
  component (see `build.rs`); in the browser the same import is satisfied
  externally by passing a `providers` object into `initialize()`
  (`www/aws-cli/src/index-browser.ts`).

- **`packages/wasi-engine/`**: Native wasmtime runner for testing
  - Loads and executes WASM components via wasmtime, picking which composed
    component to load based on the first CLI argument (the service token,
    e.g. `s3`) — see `SERVICES` in `src/main.rs`
  - **Critical**: `build.rs` composes each service component with
    `providers-adapter` (native) and transpiles each to JavaScript bindings
    (browser) using `js-component-bindgen`, looping over `SERVICE_COMPONENTS`
  - Generated JS/TS bindings output to `www/aws-cli/component/<service>/`
    for each service
  - This is how the WASM components become usable in the browser

### Web Application (`www/`)

- **Main entry**: `src/index.tsx` - React application with xterm.js integration
- **Terminal UI**: `src/web-shell.ts` - integrates wasm-terminal with WASM execution
- **AWS Commands**: `src/aws-command.ts` - bridges terminal to WASM component,
  passing the invoked service token (e.g. `s3`) through so only the matching
  component is fetched/instantiated
- **Filesystem**: `src/wasi-filesystem.ts` - WASI filesystem implementation using native-file-system-adapter
- **Terminal Package**: `wasm-terminal/` - Local TypeScript terminal addon
  - `src/index.ts` - Main WasmTerminal class (WASI Preview2 focus)
  - `src/LineBuffer.ts` - Line buffering for stdout/stderr
  - `src/History.ts` - Command history management
  - **Key Fix**: Resolved circular dependency causing stack overflow
- **Component Package**: `aws-cli/` - npm package wrapping WASM component(s)
  - `component/<service>/` - auto-generated JS bindings per service, from
    `wasi-engine/build.rs`
  - `src/index-browser.ts` - browser-specific initialization (TypeScript);
    `initialize(service, providers, config)` dynamically imports the
    component module matching `service` (see `loadComponentModule`)
  - `src/index.ts` - Node.js compatibility (TypeScript)

## Development Workflow

### Adding a New AWS Service

Each service is its own crate/component (`packages/aws-cli-<service>/`) —
there's no shared monolith to add into.

1. Create `packages/aws-cli-<service>/`, mirroring an existing crate (e.g.
   `aws-cli-sts` for a single-client service, `aws-cli-s3` if two top-level
   commands share one SDK client): `Cargo.toml` (own `aws-sdk-<service>` +
   `aws-cli-common` deps, `[package.metadata.component]`), `wit/world.wit`
   (imports `component:providers-adapter/providers`), `src/lib.rs`,
   `src/config.rs` (copy verbatim — it's generic), `src/test_utils.rs`
   (`pub use aws_cli_common::test_utils::*;`), `src/commands.rs`.
2. Add the service's operations via `tools/generate-ops` (see below) rather
   than hand-writing the SDK-calling logic — add rows to its CSV and run it
   once the crate skeleton above exists; it writes each operation's
   `src/<service>/<operation>.rs` and wires `mod.rs`/`commands.rs`
   automatically.
3. Add a test per new operation in `src/<service>/tests.rs` — the generator
   deliberately never touches this file (see below), so this step stays
   manual.
4. Register the crate in: workspace `Cargo.toml` (covered automatically by
   the `packages/*` glob), `packages/wasi-engine/build.rs`'s
   `SERVICE_COMPONENTS`, `packages/wasi-engine/src/main.rs`'s `SERVICES`,
   and `www/aws-cli/src/index-browser.ts`'s `loadComponentModule` switch
5. Build WASM: `cargo component build -p aws-cli-<service> --target wasm32-wasip2`
6. Build transpiler: `cd packages/wasi-engine && cargo build` (triggers `build.rs`)

### Adding Operations to an Existing Service (`tools/generate-ops`)

**Always use this tool to add new operations** (to a new or existing service
crate) instead of hand-writing the SDK call/response-mapping logic — it
generates that straight from the real AWS Smithy model, which is far less
error-prone than guessing field names/types by hand.

1. Add a `service,operation` row to
   `tools/generate-ops/aws-cli-operations.csv` for each new operation (CSV
   service token matches the crate's directory suffix, e.g. `ec2`,
   `cognito-idp`; operation in kebab-case, e.g. `describe-images`).
2. If the service is new, or its real AWS SDK crate name or Smithy model
   filename doesn't follow the `aws-sdk-<service>`/`<service>.json` default,
   add an override in `tools/generate-ops/src/services.rs`
   (`sdk_crate`/`smithy_model_name`/`service_id`/`crate_dir` — see existing
   entries like `configservice` → `config` for examples).
3. Run `cargo run --manifest-path tools/generate-ops/Cargo.toml`. For each
   new `service,operation` row whose `<operation>.rs` file doesn't already
   exist, it:
   - downloads/caches the service's Smithy model from
     `awslabs/aws-sdk-rust`, parses the operation's real input/output shapes,
     and writes `packages/aws-cli-<service>/src/<service>/<operation>.rs`
     with correctly-typed clap args and SDK builder/response-mapping code
   - auto-wires the new operation into that service's `mod.rs` (new
     `pub mod` line) and `commands.rs` (import, enum variant, dispatch arm)
     via targeted text insertion — falls back to printing a `WARN` and
     leaving `commands.rs` for manual wiring if its structure doesn't match
     the expected one-enum-plus-dispatch-match shape
   - **never** touches `tests.rs` — write each new operation's test by hand,
     mirroring the existing tests in that file (same `SmithyProtocol`
     variant, same `aws-cli-common::test_utils` HTTP-replay-mock pattern)
   - is safe to re-run: any operation whose file already exists is left
     completely untouched, including its `mod.rs`/`commands.rs` wiring
4. Run `cargo fmt -p aws-cli-<service>`, then `cargo check`/`cargo test`/
   `cargo clippy --all-targets --all-features --no-deps` for that crate, then
   `cargo component build -p aws-cli-<service> --target wasm32-wasip2`, then
   rebuild `wasi-engine` (`cd packages/wasi-engine && cargo build`) to
   recompose/retranspile the updated component.
5. Deeply nested response fields are intentionally skipped or dumped via
   `format!("{:?}", ...)` by the generator — this project's convention is to
   expose top-level list/describe + get-by-id operations with their simple
   scalar fields, not every nested sub-structure.

### Testing WASM Components

Tests use `#[wstd::test]` attribute (not standard `#[tokio::test]`) for WASI compatibility.

```bash
# Run all component tests
cargo component test --workspace --target wasm32-wasip2 --exclude wasi-engine --exclude aws-cli-integration-tests --exclude aws-cli-common

# Run with verbose logging
RUST_LOG=trace RUST_BACKTRACE=1 WASMTIME_BACKTRACE_DETAILS=1 \
  cargo component test --workspace --target wasm32-wasip2 --exclude wasi-engine --exclude aws-cli-integration-tests --exclude aws-cli-common

# Run a specific test
cargo component test -p aws-cli-sts -- default_config
```

The test runner is configured in `.cargo/config.toml` to use wasmtime with WASI CLI and HTTP support enabled.

### Build System Details

The **critical build dependency** is `packages/wasi-engine/build.rs`:

- Reads each service's compiled `aws_cli_<service>.wasm` from
  `target/wasm32-wasip2/{profile}/` (see `SERVICE_COMPONENTS`)
- Transpiles each to JavaScript using `js-component-bindgen`
- Outputs TypeScript definitions and JS modules to
  `www/aws-cli/component/<service>/`
- This must run after `cargo component build` for browser integration

Build profile detection: `debug` vs `release` based on `cfg!(debug_assertions)`.

## local-echo Package

Local echo controller for xterm.js - internalized TypeScript implementation.

### Structure

```
www/local-echo/
├── package.json         # TypeScript package for local echo
├── LICENSE              # MIT license (from original local-echo project)
├── README.md            # Usage documentation
└── src/
    ├── index.ts         # LocalEcho class implementation
    └── index.d.ts       # Type definitions (auto-generated)
```

### Origin and Modifications

This is a TypeScript rewrite of [local-echo](https://github.com/wavesoft/local-echo) by Ioannis Charalampidis (MIT License), with key modifications:

- **TypeScript migration** - Full type safety and modern ES modules
- **Paste fix** - Bulk insert for pasted content prevents visual duplication on long wrapped lines
- **Cursor positioning fix** - Changed `col > maxCols` to `col >= maxCols` in `offsetToColRow` to fix cursor misalignment on line 3+
- **xterm.js v6 API** - Updated for latest xterm API (removed old .on/.off event methods)
- **Removed autocomplete** - Stripped out autocomplete functionality (not needed for this project)

### Key Fixes

1. **Paste handling** (lines 397-411 in index.ts):

   ```typescript
   // Detect paste (data.length > 3) and handle as bulk insert
   if (data.length > 3 && data.charCodeAt(0) !== 0x1b) {
     const cleanData = data.replace(/[\r\n]+/g, "");
     this.handleCursorInsert(cleanData);
     return;
   }
   ```

2. **Cursor positioning** (lines 43-57):
   ```typescript
   // Fixed: wrap when col reaches maxCols (not col > maxCols)
   if (col >= maxCols) {
     col = 0;
     row += 1;
   }
   ```

## wasm-terminal Package

### Structure

```
www/wasm-terminal/
├── package.json          # TypeScript package for WASI Preview2
├── README.md            # Usage documentation
from wasm-webterm
└── src/
    ├── index.ts         # Main WasmTerminal class
    ├── line-buffer.ts   # Line buffering (fixed circular dependency)
    ├── history.ts       # Command history
    └── types.d.ts       # Type definitions for dependencies
```

**Dependencies:**

- Uses `local-echo` (file:../local-echo) for readline-like terminal interaction

### Key Implementation Details

**LineBuffer Fix:**
The LineBuffer had a critical circular dependency bug causing stack overflow:

```typescript
// WRONG - Causes infinite recursion
this._stdoutBuffer = new LineBuffer((data) => this._stdout(data));
private _stdout(data: string) {
  this._stdoutBuffer?.write(data); // ← Calls back to _stdout infinitely
}

// CORRECT - Direct output
this._stdoutBuffer = new LineBuffer((data) => {
  this._xterm?.write(data.replace(/\n/g, "\r\n")); // ← Direct to terminal
});
private _stdout(data: string) {
  this._stdoutBuffer?.write(data); // ← No circular call
}
```

**WASI Preview2 Component Loading:**

```typescript
async _getOrFetchWasmModule(programName: string): Promise<WasmModule> {
  const response = await fetch(`${this.wasmBinaryPath}/${programName}.wasm`);
  const wasmBinary = await response.arrayBuffer();
  const module = await WebAssembly.compile(wasmBinary);
  return { name: programName, type: "wasi-preview2", module };
}
```

### Troubleshooting

**Stack Overflow Error:**

```
RangeError: Maximum call stack size exceeded at LineBuffer
```

- **Cause**: Circular dependency in output functions
- **Solution**: Already fixed in current implementation
- **Prevention**: Never call `_stdout`/`_stderr` from within the LineBuffer callback

**Module Not Found:**

```
Unable to find WASI component for command X
```

- Check that `.wasm` file exists in binaries directory
- Verify WASM is valid with `wasm-tools validate`
- Ensure it's a WASI Preview2 component: `wasm-tools component wit`

## Key Technical Constraints

### WASI Preview2 and HTTP

- Target: `wasm32-wasip2` (WASI Preview 2, not WASI Preview 1)
- HTTP requests use `wasi:http` interface via `aws-smithy-wasm` crate
- wasmtime runner configured with `-S http` to enable HTTP support
- Browser execution uses `@bytecodealliance/preview2-shim`
- **Important**: This project does NOT support Emscripten-compiled modules

### Async Runtime

- Uses `wstd` crate for WASI-compatible async runtime (not tokio directly)
- Main function: `#[wstd::main] async fn main()`
- Tests: `#[wstd::test] async fn test_name()`

### Cargo Tooling

- Requires `cargo-component` (installed via `cargo-run-bin`)
- Rust toolchain: stable with `wasm32-wasip2` target (see `rust-toolchain.toml`)
- Uses `cargo bin` to manage binary tools (see `Cargo.toml` workspace.metadata.bin)

### Size Optimization

Release profile for every service component (`.cargo/config.toml`'s wasm32 rustflags) uses:

- `opt-level = "s"` (optimize for size)
- `codegen-units = 1`
- `lto = true`
- `strip = "debuginfo"`

## Browser Integration

### Terminal System (wasm-terminal)

The project uses a custom TypeScript terminal addon (`wasm-terminal`) built on xterm.js v6:

**Key Features:**

- WASI Preview2 component focus
- Fixed circular dependency in LineBuffer (no more stack overflow)
- Command registration via `wasmTerminal.registerJsCommand("aws", handler)`
- Line buffering for proper stdout/stderr handling
- Command history with arrow key navigation
- Pipe support (`|` operator)

**Integration:**

```typescript
const wasmTerminal = new WasmTerminal("./binaries");
wasmTerminal.registerJsCommand("aws", async (argv) => {
  // Execute WASI Preview2 component
  await awsCommand(argv, ...);
});
```

**File System:**

- WASI filesystem interface implemented via `src/wasi-filesystem.ts`
- Backed by native browser File System API (no polyfills required)
- Storage persists using origin-private filesystem (`navigator.storage.getDirectory()`)
- Pre-opened directories available at `/sandbox`
- OPFS itself works in Chrome/Edge 86+, Firefox 111+, and Safari 15.2+; the
  actual cross-browser blocker is JSPI support (see Limitations below), not OPFS
- Full WASI Preview2 filesystem interface support:
  - `wasi:filesystem/preopens#get-directories` - Lists preopened directories
  - `wasi:filesystem/types#read-directory` - Directory listing
  - `wasi:filesystem/types#open-at` - Open files/directories
  - `wasi:filesystem/types#read-via-stream` - Stream reading
  - `wasi:filesystem/types#write-via-stream` - Stream writing
  - `wasi:filesystem/types#stat` - File metadata
  - Directory operations (create, remove, unlink)

### Migration from wasm-webterm

The project migrated from `wasm-webterm` (Wasmer + Emscripten) to `wasm-terminal` (WASI Preview2 only):

**Removed:**

- Wasmer WASI runtime (~500KB)
- Emscripten-specific code
- Web Worker complexity
- WAPM package fetching

**Benefits:**

- Smaller bundle size (999KB vs 1.56MB)
- Better type safety (full TypeScript)
- Standard WASI Preview2 interface
- No stack overflow bugs

## WASI Filesystem Implementation

`src/wasi-filesystem.ts` wires `wasi:filesystem` preopens to
`@bytecodealliance/preview2-shim`'s `OpfsFilesystemAdapter`, which backs the
guest-facing filesystem with the browser's Origin Private File System (OPFS).

### Architecture

```
WASI Component (AWS CLI / coreutils)
    ↓
wasi-filesystem.ts (loads OPFS dirs into the adapter)
    ↓
OpfsFilesystemAdapter (preview2-shim)
    - in-memory tree, synchronous Descriptor ops
    - debounced flush back to OPFS
    ↓
navigator.storage.getDirectory() (Origin-Private Filesystem)
```

`OpfsFilesystemAdapter` mirrors each preopened OPFS directory into an
in-memory tree once (`loadOpfsCapability`), so every guest-facing
`Descriptor` operation (read, write, stat, symlink, advisory locking) stays
fully synchronous, as WASI requires. Mutations are flushed back to OPFS
automatically in the background.

**Important:** preopens must be configured *once* per shell session
(`_setPreopens`, called from `web-shell.ts` at startup), not per command.
The adapter's in-memory tree is meant to persist across commands — re-loading
it from OPFS before every command both defeats the point and can lose writes
if a stale snapshot wins a later debounced flush.

### Interface (`src/wasi-filesystem.ts`)

- `_setPreopens(preopensConfig: Record<string, string>)` - load each host
  path (relative to the OPFS root) into the shared adapter as a preopen.
- `preopens` / `types` - re-exported directly from
  `@bytecodealliance/preview2-shim/filesystem`; pass straight through to
  `initialize()`'s `filesystem` option.

Shell redirection (`>`, `>>`) writes bytes into a preopen without going
through a WASI guest using upstream's `writeFileAt(virtualPath, path, data,
{ append })` helper from `@bytecodealliance/preview2-shim/helpers/filesystem`
directly (see `web-shell.ts`), rather than a hand-rolled descriptor walk.

```typescript
import { _setPreopens, preopens, types } from "./wasi-filesystem";

await _setPreopens({ "/": "/" });
const filesystem = { preopens, types };
await initialize(providers, { filesystem, /* ... */ });
```

### Limitations

- **Browser compatibility** - The generated component bindings require the
  WebAssembly JS Promise Integration (JSPI) proposal
  (`WebAssembly.Suspending`/`WebAssembly.promising`) to invoke async host
  imports (fetch-backed credentials, filesystem I/O) without blocking - jco has
  no non-JSPI fallback for components with async host imports. Chromium,
  Firefox 155+ and Safari 27+ support JSPI. `web-shell.ts` detects this at
  startup (`isJspiSupported`) and shows a clear warning/error instead of the
  cryptic `TypeError: undefined is not a constructor (evaluating 'new
  WebAssembly.Suspending(...))'` that unsupported browsers throw otherwise.
  OPFS itself (used for the filesystem) is not the blocker - it's supported in
  Chrome/Edge 86+, Firefox 111+, and Safari 15.2+.
- **Storage quotas** - Subject to browser storage limits (typically 10-50% of free disk space)
- **Security restrictions** - Subject to same-origin policy and browser permissions

## CI/CD

GitHub Actions workflows:

- **CI** (`.github/workflows/ci.yml`): Build, format check, clippy, test
- **Deploy** (`.github/workflows/deploy.yml`): Build web app and deploy to GitHub Pages

Caching strategy includes cargo registry, target directory, and cargo-run-bin tools.

## Integration Tests

`packages/aws-cli-integration-tests/tests/integration_test.rs` runs the composed CLI against the
[AWS emulator](https://xsavikx.github.io/aws-emulator-docker/).

- Locally: `make test-integration` starts the Docker image, runs the tests, and stops the container.
- CI: the `integration-tests` job runs after `build` and starts the emulator with `xSAVIKx/run-aws-emulator@v1`.
- The tests read `AWS_ENDPOINT_URL`, `AWS_CA_BUNDLE`, and `AWS_SHARED_CREDENTIALS_FILE`, and need the host `aws` CLI to create resources.
- `wasi-engine` forwards `AWS_*` variables and trusts `AWS_CA_BUNDLE` only when `WASI_ENGINE_FORWARD_AWS_ENV` is set.
