# Corex-Xorion

Corex-Xorion is a desktop application built with Tauri 2 and Rust. It provides a dedicated desktop environment for accessing the Corex-Xorion experience on Perchance.

## Features

- Built with Tauri 2 and Rust.
- Lightweight Windows desktop application.
- Integrated Perchance interface.
- Custom application window and icon.
- Custom User-Agent.
- Single-instance application support.
- External links open in the default system browser.
- WebView2 browser arguments configuration.
- JavaScript interface customization.

## Technologies

- Rust
- Tauri 2
- JavaScript
- HTML
- WebView2

## Project Structure

```text
Corex-xorion/
├── ressources/
│   ├── corex-xorion.ico
│   └── disabled
├── src-tauri/
│   ├── src/
│   │   └── main.rs
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── web/
│   └── index.html
├── index.js
├── package.json
├── package-lock.json
└── README.md
```

## Requirements

- Windows 10 or later.
- Rust and Cargo.
- Node.js and npm.
- Microsoft Edge WebView2 Runtime.
- Tauri development prerequisites.

## Development

Install the dependencies:

```bash
npm install
```

Start the development environment:

```bash
npm run dev
```

## Build

Build the Windows application:

```bash
npm run build
```

The NSIS installer is generated in:

```text
src-tauri/target/release/bundle/nsis/
```
