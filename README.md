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

## Try the preview

Use [Mitos with the experimental 0.3 API](https://github.com/mitos-editor/mitos/pull/1519).
Check `ms --health --summary` before installing. Download the `plugin` artifact
from this branch’s CI run, unzip it and run

```fish
ms --install-plugin rest.tar.gz
```

The public release still works with API 0.2.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_rest.wasm -o plugin.wasm
ms --package-plugin . rest.tar.gz
```
