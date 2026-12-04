# Changelog

## 1.1.2 — candidate, native regression verification pending

- Route macOS native termination requests through the existing save-before-quit handshake. v1.1.1's custom Cmd+Q menu saved correctly, but OS termination could bypass it and lose pending edits.
- Preserve explicit Quit retries after a window initializes or closes; ignore stale save replies from earlier requests.
- Add shutdown coordination regression tests. Release requires the actual Mac close-app reproduction, Cmd+Q, and failed-save cancellation/retry checks to pass.

## 1.1.1

- Developer ID signed, notarized and stapled Apple Silicon and Intel distribution.
- Markdown sanitization, user-local note paths, serialized saves, save-before-menu-quit and atomic file replacement.
