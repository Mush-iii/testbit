# PULS3 qBit

Rust rewrite of qBittorrent (MVP). Engine: `librqbit` (pure Rust, no libtorrent/Qt). UI: GPUI, wi-notch palette (Black / Charcoal), pill controls, rounded cards.

## Build
    cargo run --release                      # needs Rust >= 1.90 (edition 2024)
    cargo run --release -- "magnet:?xt=..."  # add on launch
Downloads: `~/Downloads/puls3-qbit` (override: `PULS3_DOWNLOADS`).
Linux needs GPUI deps: libxkbcommon-x11, libwayland, libvulkan, libfontconfig, libfreetype.

## Done
add magnet / .torrent path / URL (clipboard paste or CLI), pause/resume/remove, live speeds + ETA, filters, theme toggle, session persistence/fast-resume.

## Not yet (vs qBit Enhanced)
trackers/peers/files panes, per-file selection, categories/tags, RSS, search plugins, WebUI/API, speed limits + scheduler, IP filter, auto-ban of leech peers (the "Enhanced" bits), text-input dialog, tray.
