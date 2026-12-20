# Lilyco Convert
Goal: local MD / HTML / DOCX conversion and plain text export.
Design: extension allowlist to fixed Pandoc arguments, sandbox, no shell or client-provided paths over HTTP. Warnings fail conversion rather than silently drop resources. The CLI persists a temporary file without overwriting existing files. No PDF, external media, batch or layout fidelity guarantees. Only process trusted documents: timeout and byte limits are not OS memory isolation.
Run from repository root with an independently installed Pandoc (tested 3.9); for this workstation only:
    export PATH="$PWD/data:$PATH"
    cargo test --workspace
    cargo run --bin convert-server
    cargo run --bin convert-app -- --input note.md --output note.docx --json
Pandoc is an external GPL tool, not checked in or linked. Install separately on new hosts.

## Web
Keep a built lilyco-ui checkout beside this repository (web/dist-lib required). Start the Rust server first. In a second terminal:
    cd web
    bun install --frozen-lockfile
    bun x vite build
    bun x vite preview
Loopback-only development; use same-origin /api proxy, no cross-origin access. Settings: settings.toml; UI strings: web/labels.toml. Restart both processes after port changes. Regenerate contract with bun x openapi-typescript http://127.0.0.1:PORT/openapi.json -o api.ts from web/. No persistent history. Verified locally on Linux, not packaged for release.
