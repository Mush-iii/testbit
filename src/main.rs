#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
mod theme;
mod ui;

use gpui::{prelude::*, *};
use std::{path::PathBuf, time::Duration};

fn data_dir() -> PathBuf {
    std::env::var_os("PULS3_DOWNLOADS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            home.join("Downloads").join("puls3-qbit")
        })
}

fn main() {
    let engine = engine::Engine::start(data_dir()).expect("engine start failed");
    // magnets / .torrent paths passed on the command line
    for arg in std::env::args().skip(1) {
        engine.add(arg, false);
    }
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(980.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("PULS3 qBit".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx: &mut Context<ui::Qbit>| {
                    let app = ui::Qbit::new(engine.clone());
                    // 500ms refresh loop
                    cx.spawn(async move |this, cx| {
                        loop {
                            cx.background_executor().timer(Duration::from_millis(500)).await;
                            if this.update(cx, |app, cx| app.refresh(cx)).is_err() {
                                break;
                            }
                        }
                    })
                    .detach();
                    app
                })
            },
        )
        .expect("open window");
        cx.activate(true);
    });
}
