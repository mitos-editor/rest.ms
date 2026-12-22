# HTTP requests for Mitos

Place the cursor on a request and run `:rest.send`. Review the method and URL before confirming. Press Esc to cancel.

```http
GET https://example.com/
###
HEAD https://example.com/
```

This version uses `curl` for public GET and HEAD requests. Keep secrets out of the URL. Other local processes can see command arguments. Headers and request bodies are unsupported. The plugin does not follow redirects. The preview shows headers and up to 50,000 characters, with a 128 KiB download limit and a 20 second timeout.

## Install

Use the experimental Mitos plugin API 0.2. Check your version with
`ms --health --summary`.

```fish
ms --install-plugin mitos-editor/rest.ms
```

In an open editor, run `:plugin-reload rest`. Only run tools in a project you trust. Use `:workspace-trust` to review access.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_rest.wasm -o plugin.wasm
ms --package-plugin . rest.tar.gz
```
