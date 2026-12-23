# HTTP requests for Mitos

Place the cursor on a request and run `:rest.send`. Review the method and URL before confirming. Press Esc to cancel.

```http
GET https://example.com/
###
POST https://example.com/items
Content-Type: application/json

{"title":"Example"}
```

Use GET, HEAD, POST, PUT, PATCH or DELETE. Leave a blank line before a
text body. Check the URL, headers and body before confirming. Avoid putting
secrets in documents. The plugin passes request data to [curl](https://curl.se/docs/manpage.html#-K)
over standard input and does not follow redirects. The preview shows headers
and up to 50,000 characters, with a 128 KiB download limit and a 20 second timeout.

## Install

Check that `ms --health --summary` shows plugin API 0.3, then run

```fish
ms --install-plugin mitos-editor/rest.ms
```

If you still use API 0.2, pin [v0.1.0](https://github.com/mitos-editor/rest.ms/releases/tag/v0.1.0) in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml).

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_rest.wasm -o plugin.wasm
ms --package-plugin . rest.tar.gz
```
