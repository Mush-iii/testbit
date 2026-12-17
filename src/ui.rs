use crate::engine::{bytes, rate, Engine, Row, State};
use crate::theme::Theme;
use gpui::{prelude::*, *};

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Downloading,
    Seeding,
    Paused,
}

impl Filter {
    const ALL: [(Filter, &'static str); 4] = [
        (Filter::All, "All"),
        (Filter::Downloading, "Downloading"),
        (Filter::Seeding, "Seeding"),
        (Filter::Paused, "Paused"),
    ];
    fn matches(self, r: &Row) -> bool {
        match self {
            Filter::All => true,
            Filter::Downloading => matches!(r.state, State::Downloading | State::Checking),
            Filter::Seeding => r.state == State::Seeding,
            Filter::Paused => matches!(r.state, State::Paused | State::Error(_)),
        }
    }
}

pub struct Qbit {
    engine: Engine,
    rows: Vec<Row>,
    filter: Filter,
    theme: Theme,
    charcoal: bool,
}

impl Qbit {
    pub fn new(engine: Engine) -> Self {
        let rows = engine.snapshot();
        Self { engine, rows, filter: Filter::All, theme: Theme::black(), charcoal: false }
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.rows = self.engine.snapshot();
        cx.notify();
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
            for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                self.engine.add(line.to_string(), false);
            }
        }
        self.refresh(cx);
    }
}

fn pill(t: Theme, label: &str, active: bool) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("pill-{label}")))
        .px(px(12.))
        .py(px(5.))
        .rounded_full()
        .text_size(px(12.))
        .cursor_pointer()
        .border_1()
        .border_color(rgb(if active { t.accent } else { t.border }))
        .bg(rgb(if active { t.selected } else { t.control }))
        .text_color(rgb(t.ink))
        .hover(move |s| s.bg(rgb(t.hover)))
        .child(label.to_string())
}

fn icon_btn(t: Theme, id: impl Into<ElementId>, glyph: &str) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(28.))
        .h(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(t.control))
        .text_color(rgb(t.ink))
        .text_size(px(13.))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(t.hover)))
        .child(glyph.to_string())
}

impl Render for Qbit {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let (dl, ul) = self.rows.iter().fold((0.0, 0.0), |a, r| (a.0 + r.dl_bps, a.1 + r.ul_bps));
        let visible: Vec<Row> =
            self.rows.iter().filter(|r| self.filter.matches(r)).cloned().collect();

        // ── header "notch" pill ──
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(18.))
            .py(px(10.))
            .rounded(px(22.))
            .bg(rgb(t.card))
            .border_1()
            .border_color(rgb(t.border))
            .child(
                div().flex().items_center().gap(px(10.))
                    .child(div().text_size(px(15.)).text_color(rgb(t.accent)).child("PULS3 qBit"))
                    .child(div().text_size(px(12.)).text_color(rgb(t.muted))
                        .child(format!("{} torrents", self.rows.len()))),
            )
            .child(
                div().flex().items_center().gap(px(14.)).text_size(px(12.))
                    .child(div().text_color(rgb(t.ok)).child(format!("↓ {}", rate(dl))))
                    .child(div().text_color(rgb(t.accent)).child(format!("↑ {}", rate(ul))))
                    .child(
                        pill(t, "Paste magnet", false)
                            .on_click(cx.listener(|this, _, _, cx| this.paste(cx))),
                    )
                    .child(
                        pill(t, if self.charcoal { "Charcoal" } else { "Black" }, false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.charcoal = !this.charcoal;
                                this.theme = if this.charcoal { Theme::charcoal() } else { Theme::black() };
                                cx.notify();
                            })),
                    ),
            );

        // ── filter pills ──
        let mut filters = div().flex().gap(px(8.));
        for (f, label) in Filter::ALL {
            filters = filters.child(
                pill(t, label, self.filter == f)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = f;
                        cx.notify();
                    })),
            );
        }

        // ── list ──
        let mut list = div()
            .id("list")
            .flex()
            .flex_col()
            .gap(px(8.))
            .flex_1()
            .overflow_y_scroll();
        if visible.is_empty() {
            list = list.child(
                div().flex_1().flex().items_center().justify_center()
                    .text_color(rgb(t.muted)).text_size(px(13.))
                    .child("Nothing here. Copy a magnet link, hit “Paste magnet”."),
            );
        }
        for r in visible {
            let id = r.id;
            let paused = matches!(r.state, State::Paused);
            let (label, color) = match &r.state {
                State::Checking => ("Checking".to_string(), t.warn),
                State::Downloading => ("Downloading".into(), t.ok),
                State::Seeding => ("Seeding".into(), t.accent),
                State::Paused => ("Paused".into(), t.muted),
                State::Error(e) => (format!("Error: {e}"), 0xff6b6b),
            };
            let pct = (r.progress * 100.0).clamp(0.0, 100.0);
            let e1 = self.engine.clone();
            let e2 = self.engine.clone();
            list = list.child(
                div()
                    .flex().flex_col().gap(px(8.))
                    .p(px(14.))
                    .rounded(px(16.))
                    .bg(rgb(t.card))
                    .border_1().border_color(rgb(t.border))
                    .hover(move |s| s.bg(rgb(t.hover)))
                    .child(
                        div().flex().items_center().justify_between().gap(px(12.))
                            .child(
                                div().flex_1().min_w_0().truncate().text_size(px(13.))
                                    .text_color(rgb(t.ink)).child(r.name.clone()),
                            )
                            .child(
                                div().flex().gap(px(6.))
                                    .child(
                                        icon_btn(t, ("toggle", id), if paused { "▶" } else { "⏸" })
                                            .on_click(move |_, _, _| {
                                                if paused { e1.resume(id) } else { e1.pause(id) }
                                            }),
                                    )
                                    .child(
                                        icon_btn(t, ("remove", id), "✕")
                                            .on_click(move |_, _, _| e2.remove(id, false)),
                                    ),
                            ),
                    )
                    .child(
                        div().h(px(6.)).w_full().rounded_full().bg(rgb(t.control)).child(
                            div().h_full().rounded_full().bg(rgb(color)).w(relative(pct / 100.0)),
                        ),
                    )
                    .child(
                        div().flex().justify_between().text_size(px(11.)).text_color(rgb(t.muted))
                            .child(div().text_color(rgb(color)).child(format!("{label} · {pct:.1}%")))
                            .child(format!("{} / {}", bytes(r.down), bytes(r.total)))
                            .child(format!("↓ {}  ↑ {}", rate(r.dl_bps), rate(r.ul_bps)))
                            .child(r.eta.clone().map(|e| format!("ETA {e}")).unwrap_or_default()),
                    ),
            );
        }

        div()
            .size_full()
            .flex().flex_col().gap(px(12.))
            .p(px(14.))
            .bg(rgb(t.base))
            .text_color(rgb(t.ink))
            .child(header)
            .child(filters)
            .child(list)
    }
}
