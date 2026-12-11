# 页屿 / PAGEISLE

A small always-on-top Windows 11 desktop note for puzzle games, Werewolf records and AI-agent ideas.

## Development

```powershell
npm install
npm run dev
```

The Tauri build uses the Visual Studio 2022 C++ tools already installed on this machine.

## Build installer

```powershell
npm run build
```

The NSIS installer is written under `src-tauri/target/release/bundle/nsis`.

## Build portable version

```powershell
npm run build:portable
```

The portable app is written to `dist-portable/PageIsle`.

Portable mode stores notes and settings in `data/` beside `PageIsle.exe`. Installed mode uses the normal Windows application-data directory.
