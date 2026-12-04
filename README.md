# PeachLeaf

<p align="center">
  <img src="app-icon.png" alt="PeachLeaf 로고" width="128" height="128">
</p>

<p align="center">
  A beautiful, lightweight markdown sticky notes application for macOS.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-macOS-lightgrey" alt="Platform">
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="License">
</p>

## Overview

PeachLeaf is a native macOS application that brings the simplicity of sticky notes with the power of markdown. Create multiple floating note windows, customize their appearance, and organize your thoughts with markdown formatting and inline images.

## Features

### 📝 Markdown Editing
- Full markdown syntax support with live preview
- Syntax highlighting with CodeMirror 6
- Switch between edit and preview modes
- Auto-save with 500ms debounce

### 🖼️ Image Support
- Paste images directly from clipboard (⌘V)
- Drag and drop images into notes
- Inline image preview while editing
- Resize images with 8-directional handles
- Maintain aspect ratio during resize
- Images stored locally with your notes

### 🎨 Customization
- Choose from predefined color palettes
- Separate background and text colors
- Persistent color settings per note
- Font size adjustment (5 levels)

### 🪟 Window Management
- Create multiple independent note windows
- Drag windows anywhere on screen
- Resize notes to your preference
- Multi-monitor support with position persistence
- Auto-restore windows on app launch

### ⌨️ Keyboard Shortcuts
- `⌘N` - Create new note
- `⌘W` - Close current note
- `⌘M` - Toggle edit/preview mode
- `⌘V` - Paste image from clipboard
- `⌘Z` / `⌘⇧Z` - Undo / Redo
- `Delete` / `Backspace` - Delete selected image

## Installation

[v1.1.2](https://github.com/hada0127/peach-leaf/releases/tag/v1.1.2) passed native regression tests on Apple Silicon (macOS 27.2.1): pending edits survived immediate OS termination (`close-app`), Cmd+Q, and overlapping native/menu quit requests with two edited notes. Save failures prevented termination and preserved the existing files; retries after restoring write access saved the edits and exited. Menu retries were tested outside the existing 300ms same-menu debounce interval. Two-window content restoration also passed. Both Apple Silicon and Intel apps and DMGs are signed with **Developer ID Application: eunkyu lee (WBL49792F2)**, Apple-notarized and stapled. Strict signature, Gatekeeper and read-only DMG copy/installation checks passed. Eight targeted native QA cases passed; the final ARM app executable hash matches the tested app. See [CHANGELOG](CHANGELOG.md).

The v1.1.1 OS-termination data-loss defect does not affect its tested custom Cmd+Q path. Update to v1.1.2; if staying on v1.1.1, quit with Cmd+Q. Intel hardware execution and logout/shutdown continuation have not been tested.

Version [v1.1.1](https://github.com/hada0127/peach-leaf/releases/tag/v1.1.1) provides Apple Silicon (`aarch64`) and Intel (`x64`) DMGs signed with **Developer ID Application: eunkyu lee (WBL49792F2)**. Both apps and DMGs are Apple-notarized and stapled; strict signature, Gatekeeper and mounted-DMG copy checks passed. Subsequent Apple Silicon native QA passed launch and custom Cmd+Q, but found the OS-termination defect described above. Intel runtime execution and Dock Quit/logout remain unverified. The existing Svelte type check still reports 7 errors; native builds and the JavaScript/Rust regression tests passed.

Download a DMG for your Mac from [Releases](https://github.com/hada0127/peach-leaf/releases). Check the release notes for the architectures offered and the signing/notarization status of that specific version; v1.1.0 and earlier releases are not notarized.

1. Choose `aarch64` for Apple Silicon or `x64` for Intel when available.
2. Open the DMG and drag PeachLeaf into Applications.
3. Open PeachLeaf from Applications. macOS may ask you to confirm opening a downloaded app.

For releases that include `SHA256SUMS`, verify the downloaded DMG using `shasum -a 256` and compare it with the matching entry.

If macOS blocks the app or reports damage, stop and check the release notes or [report the issue](https://github.com/hada0127/peach-leaf/issues). Do not remove quarantine, replace the signature, or disable Gatekeeper.

## Usage

### Creating Notes

1. **First Launch**: A default note window will appear
2. **New Note**: Press `⌘N` or select `File → New Note` from the menu
3. **Start Typing**: Click anywhere in the note to start editing

### Working with Images

#### Adding Images
- **Paste**: Copy an image and press `⌘V` in the editor
- **Drag & Drop**: Drag image files directly into the note

#### Resizing Images
1. Click on an image to select it
2. Drag any of the 8 resize handles (corners or edges)
3. The image will maintain its aspect ratio

#### Deleting Images
- Click on an image to select it
- Press `Delete` or `Backspace`

### Customizing Colors

1. Select `Color → Choose Color...` from the menu
2. Click on a color palette
3. The color picker will close automatically

### Switching Modes

- **Edit Mode**: Full markdown editing with syntax highlighting
- **Preview Mode**: Rendered markdown view
- Toggle: Press `⌘M` or click the mode button in toolbar

### Font Sizes

Select `Font` from the menu and choose:
- Default (16px)
- Small (14px)
- Medium (18px)
- Large (20px)
- Extra Large (24px)

## File Storage

All data is stored locally in your home directory:

```
~/.peach-leaf/
├── state.json                    # Window positions and settings
└── notes/
    ├── note-1234567890.md        # Note content
    └── images/
        └── note-1234567890/      # Images for this note
            ├── image-1234567891.png
            └── image-1234567892.png
```

### Markdown Format

Notes are stored as plain markdown files with optional width comments for images:

```markdown
# My Note

Some text here.

![image](./images/note-1234567890/image-1234567891.png)<!-- width:600 -->

More text.
```

## Troubleshooting

### Notes Don't Restore on Launch
- Check `~/.peach-leaf/state.json` exists
- Verify file permissions
- Try restarting the app

### Images Not Displaying
- Ensure images are in `~/.peach-leaf/notes/images/`
- Check markdown syntax: `![alt](./images/note-id/image.png)`
- Verify image files exist on disk

### App Won't Launch
- Check macOS version (requires macOS 10.15+)
- Download the DMG again from the official release and check its checksum and release notes.

## Technology Stack

- **Frontend**: Svelte 5, TypeScript, Vite
- **Editor**: CodeMirror 6
- **Backend**: Tauri 2.9, Rust
- **Markdown**: Marked 11.x
- **Styling**: CSS with Svelte scoped styles

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the [repository](https://github.com/hada0127/peach-leaf)
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Tauri](https://tauri.app/)
- Markdown editing powered by [CodeMirror](https://codemirror.net/)
- Markdown rendering by [Marked](https://marked.js.org/)

## Support

If you encounter any issues or have questions, please [open an issue](https://github.com/hada0127/peach-leaf/issues).

---

Made with ❤️ for macOS
