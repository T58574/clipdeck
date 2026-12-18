# ClipDeck

Cross-platform desktop media downloader and workspace built with Tauri 2, Rust, React 19, TypeScript, Tailwind CSS, and SQLite. Wraps `yt-dlp` and `ffmpeg` in a native desktop interface with multi-format downloads, browser cookie integration, queue management, and log redaction.

## Features

- **Native Desktop Runtime**: Lightweight Tauri 2 shell backed by a Rust core (`rusqlite`, process supervisor, path/secret sanitizer).
- **Multi-Format Media Downloads**: Video and audio extraction via `yt-dlp` and `ffmpeg` with format selection and metadata inspection.
- **Browser Cookie Integration**: Optional browser cookie detection and custom `cookies.txt` file support for authenticated or rate-limited sources.
- **Workspace UI**: React 19 + TypeScript + Tailwind CSS interface with theme switching, UI scaling, and download history stored in SQLite.
- **Release Automation**: GitHub Actions workflow in `.github/workflows/` for tagged releases.

## Requirements

- Node.js `>= 20` and npm
- Rust toolchain (stable) and Tauri 2 system prerequisites
- `yt-dlp` and `ffmpeg` available in `PATH` or app directory

## Development & Build

```bash
git clone https://github.com/T58574/clipdeck.git
cd clipdeck

npm install

# Run frontend + Tauri desktop app in dev mode
npm run tauri dev

# Build production desktop bundle
npm run tauri build
```

## License

MIT. See [LICENSE](LICENSE).
