use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::Result;
use excalidraw_render::{ColorMode, OutputFormat, RenderRequest, Renderer, SceneDocument, Sizing};
use gpui_kit::{
    component::{
        ActiveTheme as _, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        scroll::{ScrollableElement as _, ScrollbarAxis},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use crate::{drawing, drawing_agent};

static RASTER: async_lock::Mutex<()> = async_lock::Mutex::new(());

fn render_scene(path: &Path, dark: bool) -> Result<Option<Arc<RenderImage>>> {
    let bytes = drawing::read(path)?;
    let scene = SceneDocument::parse(&bytes)?;
    let data: serde_json::Value = serde_json::from_slice(&bytes)?;
    if data["elements"]
        .as_array()
        .is_some_and(|items| items.iter().all(|item| item["isDeleted"] == true))
    {
        return Ok(None);
    }
    let render =
        |sizing| -> Result<_> {
            let request = RenderRequest::builder(OutputFormat::Png)
                .color_mode(if dark {
                    ColorMode::Dark
                } else {
                    ColorMode::Light
                })
                .padding(32.)
                .sizing(sizing)
                .build()?;
            let output = Renderer::new().render(&scene, &request)?;
            Ok(image::load_from_memory_with_format(
                output.artifact().bytes(),
                image::ImageFormat::Png,
            )?
            .into_rgba8())
        };
    let mut image = render(Sizing::MaxDimension(1440.))?;
    // MaxDimension only shrinks. Rerasterize small scenes before fitting them to the window.
    let side = image.width().max(image.height());
    if side < 960
        && let Ok(sharp) = render(Sizing::Scale(1280. / f64::from(side)))
    {
        image = sharp;
    }
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Ok(Some(Arc::new(RenderImage::new(vec![image::Frame::new(
        image,
    )]))))
}

pub struct DrawingView {
    path: PathBuf,
    image: Option<Arc<RenderImage>>,
    error: Option<String>,
    loaded: bool,
    watch: Option<Task<()>>,
    dark: bool,
    zoom: f32,
    scroll: ScrollHandle,
    copied: Option<Task<()>>,
}

impl DrawingView {
    pub fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx| this.suspend(cx)).detach();
        Self {
            path,
            image: None,
            error: None,
            loaded: false,
            watch: None,
            dark: false,
            zoom: 1.,
            scroll: ScrollHandle::new(),
            copied: None,
        }
    }

    pub fn suspend(&mut self, cx: &mut App) {
        self.watch = None;
        self.loaded = false;
        self.copied = None;
        if let Some(image) = self.image.take() {
            cx.drop_image(image, None);
        }
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.watch = None;
        cx.notify();
    }

    pub fn zoom(&mut self, delta: Option<f32>, cx: &mut Context<Self>) {
        self.zoom = delta.map_or(1., |step| (self.zoom + step).clamp(0.5, 4.));
        if self.zoom <= 1. {
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        cx.notify();
    }

    fn watch_file(&mut self, cx: &mut Context<Self>) {
        let dark = cx.theme().is_dark();
        if self.watch.is_some() && self.dark == dark {
            return;
        }
        self.dark = dark;
        let path = self.path.clone();
        let executor = cx.background_executor().clone();
        // Only one render in flight. Rapid edits coalesce into the latest disk version.
        self.watch = Some(cx.spawn(async move |this, cx| {
            let mut last = None;
            loop {
                let file = path.clone();
                let (stamp, result) = executor
                    .spawn(async move {
                        let stamp = std::fs::metadata(&file)
                            .and_then(|m| Ok((m.modified()?, m.len())))
                            .ok();
                        if last == Some(stamp) {
                            return (stamp, None);
                        }
                        let _guard = RASTER.lock().await;
                        (stamp, Some(render_scene(&file, dark)))
                    })
                    .await;
                last = Some(stamp);
                if let Some(result) = result
                    && this
                        .update(cx, |view, cx| {
                            match result {
                                Ok(image) => {
                                    if let Some(old) = std::mem::replace(&mut view.image, image) {
                                        cx.drop_image(old, None);
                                    }
                                    view.loaded = true;
                                    view.error = None;
                                }
                                Err(error) => {
                                    view.error = Some(format!("Could not update drawing. {error}"))
                                }
                            }
                            cx.notify();
                        })
                        .is_err()
                {
                    break;
                }
                executor.timer(Duration::from_millis(120)).await;
            }
        }));
    }
}

impl Render for DrawingView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.watch_file(cx);
        let muted = cx.theme().muted_foreground;
        let zoom = self.zoom;
        v_flex()
            .id("drawing-view")
            .size_full()
            .min_h_0()
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .bg(cx.theme().title_bar)
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(div().text_xs().text_color(muted).child("Excalidraw"))
                    .child(div().flex_1())
                    .child(
                        Button::new("draw-mcp")
                            .small()
                            .ghost()
                            .label(if self.copied.is_some() {
                                "Config copied"
                            } else {
                                "Copy MCP config"
                            })
                            .tooltip("Connect an AI agent to this drawing")
                            .on_click(cx.listener(|this, _, _, cx| {
                                match drawing_agent::config(&this.path) {
                                    Ok(config) => {
                                        cx.write_to_clipboard(ClipboardItem::new_string(config));
                                        this.copied = Some(cx.spawn(async move |this, cx| {
                                            cx.background_executor()
                                                .timer(Duration::from_secs(2))
                                                .await;
                                            _ = this.update(cx, |this, cx| {
                                                this.copied = None;
                                                cx.notify();
                                            });
                                        }));
                                    }
                                    Err(err) => this.error = Some(err.to_string()),
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("drawing-out")
                            .small()
                            .ghost()
                            .icon(IconName::Minus)
                            .accessibility_label("Zoom out")
                            .on_click(cx.listener(|this, _, _, cx| this.zoom(Some(-0.25), cx))),
                    )
                    .child(
                        Button::new("drawing-fit")
                            .small()
                            .ghost()
                            .label(if zoom == 1. {
                                "Fit".to_string()
                            } else {
                                format!("{:.0}%", zoom * 100.)
                            })
                            .tooltip("Fit drawing (Ctrl+0)")
                            .on_click(cx.listener(|this, _, _, cx| this.zoom(None, cx))),
                    )
                    .child(
                        Button::new("drawing-in")
                            .small()
                            .ghost()
                            .icon(IconName::Plus)
                            .accessibility_label("Zoom in")
                            .on_click(cx.listener(|this, _, _, cx| this.zoom(Some(0.25), cx))),
                    ),
            )
            .when_some(self.image.as_ref(), |body, image| {
                body.child(
                    div()
                        .id("drawing-scroll")
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_scroll()
                        .track_scroll(&self.scroll)
                        .scrollbar(&self.scroll, ScrollbarAxis::Both)
                        .child(
                            div()
                                .w(relative(zoom.max(1.)))
                                .h(relative(zoom.max(1.)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    img(image.clone())
                                        .w(relative(zoom.min(1.)))
                                        .h(relative(zoom.min(1.)))
                                        .object_fit(ObjectFit::Contain),
                                ),
                        ),
                )
            })
            .when(self.image.is_none(), |body| {
                body.child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p_4()
                        .text_sm()
                        .text_color(muted)
                        .child(self.error.clone().unwrap_or_else(|| {
                            if self.loaded {
                                "Connect an agent or edit this file to start drawing.".into()
                            } else {
                                "Opening drawing…".into()
                            }
                        })),
                )
            })
            .when(self.image.is_some(), |body| {
                body.when_some(self.error.clone(), |body, message| {
                    body.child(
                        div()
                            .px_3()
                            .py_1()
                            .text_sm()
                            .text_color(cx.theme().danger)
                            .child(message),
                    )
                })
            })
    }
}
