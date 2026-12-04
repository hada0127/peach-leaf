# Changelog

## 1.1.2 — 2026-12-05

- Route macOS native termination requests through the existing save-before-quit handshake. v1.1.1's custom Cmd+Q menu saved correctly, but OS termination could bypass it and lose pending edits.
- Preserve explicit Quit retries after a window initializes or closes; ignore stale save replies from earlier requests.
- Both architecture CI builds passed, with 7 JavaScript and 7 Rust tests per runner, including shutdown coordination regressions.
- Apple Silicon native QA passed immediate pending-edit OS termination, Cmd+Q, two-note duplicate native/menu quit, relaunch restoration, and failed-save cancellation/recovery. Evidence compared actual observed UI text against disk before and after termination.
- The first very fast menu recovery attempt did not save/exit; its failed receipt is retained. A retry outside the existing 300ms same-menu debounce interval passed. No new retry mechanism or sleep was added to the product.
- Intel hardware execution and logout/shutdown continuation are unverified. Existing Svelte type-check errors (7) remain.
- Eight targeted Apple Silicon native QA cases passed, including startup quit/retry, new empty note close and last empty window close/windowless quit. Final ARM executable hash matches the tested app.
- Both apps and DMGs are Developer ID signed, Apple-notarized and stapled; strict signature, Gatekeeper and read-only DMG copy/install checks passed.

## 1.1.1

- Developer ID signed, notarized and stapled Apple Silicon and Intel distribution.
- Markdown sanitization, user-local note paths, serialized saves, save-before-menu-quit and atomic file replacement.
