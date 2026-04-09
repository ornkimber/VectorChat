# Setup Guide for ChatGPT Archive Viewer

## Quick Start

### 1. Install Prerequisites

#### Node.js
Download and install from https://nodejs.org/ (v18 or higher)

#### Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

For Windows, download from https://rustup.rs/

### 2. Install Dependencies

```bash
npm install
```

### 3. Run Development Server

```bash
npm run tauri:dev
```

### 4. Build for Production

```bash
npm run tauri:build
```

## Platform-Specific Setup

### Windows
1. Install [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
2. Install [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (usually pre-installed)

### macOS
1. Install Xcode Command Line Tools:
```bash
xcode-select --install
```

### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
    build-essential \
    curl \
    wget \
    file \
    libxdo-dev \
    libssl-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
```

## First Run

1. Launch the app
2. Click "Import" and select your `conversations.json` file from ChatGPT export
3. Wait for import to complete
4. Start browsing and searching your conversations!

## Troubleshooting

### "cargo not found"
Rust is not installed or not in PATH. Install Rust and restart your terminal.

### "npm not found"
Node.js is not installed. Install Node.js from nodejs.org

### Build fails on Windows
Make sure you have Microsoft C++ Build Tools installed.

### App won't start
Check that:
- No other instances are running
- Database file is not corrupted
- You have write permissions in the app directory

### Import takes too long
For 81MB+ files, import can take 5-10 seconds. This is normal and only happens once.

## Getting Help

- Check the [Tauri documentation](https://tauri.app/)
- Open an issue on GitHub
- Check existing issues for solutions
