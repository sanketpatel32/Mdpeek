use std::{cell::Cell, collections::BTreeMap, path::PathBuf, rc::Rc, sync::Arc};

use gpui_kit::{
    component::{
        ActiveTheme as _, Disableable as _, IconName, Selectable as _, Sizable as _,
        WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputEvent, InputState},
        scroll::{ScrollableElement as _, ScrollbarAxis},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use crate::pdf::{Annotation, INK_COLOR, INK_WIDTH, NOTE_SIZE, PdfDocument, PdfPage};

type Annotations = BTreeMap<usize, Vec<Annotation>>;
type AfterSave = Box<dyn FnOnce(&mut Window, &mut App)>;

static PDF_WORK: async_lock::Mutex<()> = async_lock::Mutex::new(());

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tool {
    #[default]
    Browse,
    Draw,
    Highlight,
    Note,
}

struct Page {
    image: Arc<RenderImage>,
    ratio: f32,
    points: (f32, f32),
}

impl From<PdfPage> for Page {
    fn from(page: PdfPage) -> Self {
        let bitmap = image::RgbaImage::from_raw(page.width.into(), page.height.into(), page.bgra)
            .expect("PDF raster dimensions match its pixels");
        Self {
            image: Arc::new(RenderImage::new(vec![image::Frame::new(bitmap)])),
            ratio: f32::from(page.width) / f32::from(page.height),
            points: (page.width_points, page.height_points),
        }
    }
}

pub struct PdfView {
    path: PathBuf,
    document: Option<Arc<PdfDocument>>,
    page: Option<Page>,
    page_index: usize,
    visible: bool,
    loading: bool,
    load_task: Option<Task<()>>,
    saving: bool,
    error: Option<String>,
    status: Option<String>,
    tool: Tool,
    zoom: f32,
    viewport_width: Pixels,
    viewport: ScrollHandle,
    page_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    focus: FocusHandle,
    draft: Option<Annotation>,
    annotations: Annotations,
    saved: Annotations,
}

impl PdfView {
    pub fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx| this.drop_page(None, cx)).detach();
        Self {
            path,
            document: None,
            page: None,
            page_index: 0,
            visible: false,
            loading: false,
            load_task: None,
            saving: false,
            error: None,
            status: None,
            tool: Tool::Browse,
            zoom: 1.,
            viewport_width: px(640.),
            viewport: ScrollHandle::new(),
            page_bounds: Rc::default(),
            focus: cx.focus_handle(),
            draft: None,
            annotations: BTreeMap::new(),
            saved: BTreeMap::new(),
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.annotations != self.saved
    }

    pub fn focus(&self) -> FocusHandle {
        self.focus.clone()
    }

    pub fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.is_dirty() && self.draft.is_none(),
            "save or undo the PDF annotations before reloading"
        );
        anyhow::ensure!(
            !self.loading && !self.saving,
            "wait for the current PDF operation"
        );
        self.annotations.clear();
        self.saved.clear();
        self.document = None;
        self.error = None;
        self.status = None;
        if self.visible {
            self.load_page(self.page_index, window, cx);
        }
        Ok(())
    }

    pub fn suspend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.visible = false;
        self.loading = false;
        self.load_task = None;
        self.draft = None;
        self.drop_page(Some(window), cx);
        // Pending overlays still refer to the immutable source from this session.
        if self.annotations.is_empty() && !self.saving {
            self.document = None;
        }
    }

    fn drop_page(&mut self, window: Option<&mut Window>, cx: &mut App) {
        if let Some(page) = self.page.take() {
            cx.drop_image(page.image, window);
        }
        self.page_bounds.set(None);
    }

    fn load_page(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.loading = true;
        self.error = None;
        self.drop_page(Some(window), cx);
        let path = self.path.clone();
        let current = self.document.clone();
        let load = cx.background_executor().spawn(async move {
            let _worker = PDF_WORK.lock().await;
            let pdf = match current {
                Some(pdf) => pdf,
                None => Arc::new(PdfDocument::open(&path)?),
            };
            let index = index.min(pdf.page_count() - 1);
            let page = pdf.render_page(index);
            anyhow::Ok((pdf, index, page))
        });
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let result = load.await;
            _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok((pdf, index, page)) => {
                        this.document = Some(pdf);
                        this.page_index = index;
                        match page {
                            Ok(page) => this.page = Some(Page::from(page)),
                            Err(error) => {
                                this.error =
                                    Some(format!("Could not render page {}. {error:#}", index + 1))
                            }
                        }
                    }
                    Err(error) => this.error = Some(format!("Could not open PDF. {error:#}")),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn turn_page(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pdf) = self.document.as_ref().filter(|_| !self.loading) else {
            return;
        };
        let index = self
            .page_index
            .saturating_add_signed(step)
            .min(pdf.page_count() - 1);
        if index != self.page_index {
            self.draft = None;
            self.viewport.set_offset(point(px(0.), px(0.)));
            self.load_page(index, window, cx);
        }
    }

    pub fn change_zoom(&mut self, delta: Option<f32>, cx: &mut Context<Self>) {
        self.set_zoom(delta.map_or(1., |delta| self.zoom + delta), cx);
    }

    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = zoom.clamp(0.75, 2.5);
        cx.notify();
    }

    pub fn save_copy(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        after: Option<AfterSave>,
    ) {
        let Some(pdf) = self.document.clone() else {
            return;
        };
        if self.saving || self.draft.is_some() {
            return;
        }
        self.saving = true;
        self.status = None;
        let base = self
            .path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let stem = self.path.file_stem().unwrap_or_default().to_string_lossy();
        let name = format!("{stem}-annotated.pdf");
        let picked = cx.prompt_for_new_path(base, Some(&name));
        let annotations = self.annotations.clone();
        cx.spawn_in(window, async move |this, window| {
            let path = picked.await.ok().into_iter().flatten().flatten().next();
            let Some(path) = path else {
                _ = this.update_in(window, |this, _, cx| {
                    this.saving = false;
                    cx.notify();
                });
                return;
            };
            let write = window.background_spawn(async move {
                let _worker = PDF_WORK.lock().await;
                let result = if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                {
                    pdf.save_copy(&path, &annotations)
                } else {
                    anyhow::bail!("Choose a filename ending in .pdf")
                };
                Ok((path, annotations, result))
            });
            let result = write.await;
            _ = this.update_in(window, |this, window, cx| {
                this.saving = false;
                match result {
                    Ok((path, annotations, Ok(()))) => {
                        this.saved = annotations;
                        this.status = Some(format!("Saved {}", path.display()));
                        if !this.is_dirty()
                            && let Some(after) = after
                        {
                            window.defer(cx, after);
                        }
                    }
                    Ok((_, _, Err(error))) | Err(error) => {
                        this.status = Some(format!("Could not save PDF copy. {error:#}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn add_annotation(&mut self, index: usize, annotation: Annotation, cx: &mut Context<Self>) {
        self.annotations.entry(index).or_default().push(annotation);
        self.status = None;
        cx.notify();
    }

    fn begin_mark(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        if self.saving {
            return;
        }
        let Some(bounds) = self
            .page_bounds
            .get()
            .filter(|bounds| bounds.contains(&event.position))
        else {
            return;
        };
        let p = normalized(event.position, bounds);
        self.draft = match self.tool {
            Tool::Browse => return,
            Tool::Draw => Some(Annotation::Ink(vec![p])),
            Tool::Highlight => Some(Annotation::Highlight { start: p, end: p }),
            Tool::Note => {
                self.open_note(p, window, cx);
                return;
            }
        };
        cx.notify();
    }

    fn extend_mark(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(bounds) = self.page_bounds.get() else {
            return;
        };
        let p = normalized(position, bounds);
        match &mut self.draft {
            Some(Annotation::Ink(points)) => {
                if points.len() < 12_000 && points.last() != Some(&p) {
                    points.push(p);
                }
            }
            Some(Annotation::Highlight { end, .. }) => *end = p,
            _ => return,
        }
        cx.notify();
    }

    fn finish_mark(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.extend_mark(event.position, cx);
        if let Some(annotation) = self.draft.take() {
            let useful = match &annotation {
                Annotation::Ink(points) => points.len() >= 2,
                Annotation::Highlight { start, end } => start.0 != end.0 && start.1 != end.1,
                Annotation::Note { .. } => true,
            };
            if useful {
                self.add_annotation(self.page_index, annotation, cx);
            } else {
                cx.notify();
            }
        }
    }

    fn open_note(&mut self, at: (f32, f32), window: &mut Window, cx: &mut Context<Self>) {
        let index = self.page_index;
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Write a note…"));
        let focus = input.focus_handle(cx);
        let submit = move |this: &mut Self,
                           value: SharedString,
                           window: &mut Window,
                           cx: &mut Context<Self>| {
            let text = value.trim();
            if !text.is_empty() {
                window.close_dialog(cx);
                this.add_annotation(
                    index,
                    Annotation::Note {
                        at,
                        text: text.to_owned(),
                    },
                    cx,
                );
            }
        };
        cx.subscribe_in(
            &input,
            window,
            move |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    submit(this, input.read(cx).value(), window, cx);
                }
            },
        )
        .detach();
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let input = input.clone();
            let owner = owner.clone();
            dialog
                .title("Add note")
                .w(px(360.))
                .content(move |content, _, _| {
                    let field = input.clone();
                    let owner = owner.clone();
                    content.child(
                        v_flex()
                            .p_4()
                            .gap_3()
                            .child(Input::new(&input).aria_label("Note text"))
                            .child(
                                h_flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("cancel-pdf-note")
                                            .outline()
                                            .label("Cancel")
                                            .on_click(|_, window, cx| window.close_dialog(cx)),
                                    )
                                    .child(
                                        Button::new("add-pdf-note")
                                            .primary()
                                            .label("Add note")
                                            .on_click(move |_, window, cx| {
                                                let value = field.read(cx).value();
                                                _ = owner.update(cx, |this, cx| {
                                                    submit(this, value, window, cx)
                                                });
                                            }),
                                    ),
                            ),
                    )
                })
        });
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn page_marks(&self) -> &[Annotation] {
        self.annotations
            .get(&self.page_index)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    fn page_notes(&self) -> impl Iterator<Item = &str> {
        self.document
            .iter()
            .flat_map(|pdf| pdf.page_notes(self.page_index))
            .map(String::as_str)
            .chain(self.page_marks().iter().filter_map(|mark| match mark {
                Annotation::Note { text, .. } => Some(text.as_str()),
                _ => None,
            }))
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        if let Some(marks) = self.annotations.get_mut(&self.page_index) {
            marks.pop();
            if marks.is_empty() {
                self.annotations.remove(&self.page_index);
            }
            self.status = None;
            cx.notify();
        }
    }
}

impl PdfView {
    #[inline(never)]
    fn render_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let controls = cx.theme().title_bar;
        let inkable = self.page.is_some() && !self.saving;
        let count = self.document.as_ref().map_or(0, |pdf| pdf.page_count());
        h_flex()
            .flex_wrap()
            .gap_2()
            .px_2()
            .py_1()
            .bg(controls)
            .border_b_1()
            .border_color(border)
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("pdf-previous")
                            .small()
                            .ghost()
                            .icon(IconName::ChevronLeft)
                            .accessibility_label("Previous page")
                            .tooltip("Previous page")
                            .disabled(self.loading || self.page_index == 0)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.turn_page(-1, window, cx)),
                            ),
                    )
                    .child(div().text_xs().text_color(muted).child(if count == 0 {
                        "PDF".into()
                    } else {
                        format!("{} / {count}", self.page_index + 1)
                    }))
                    .child(
                        Button::new("pdf-next")
                            .small()
                            .ghost()
                            .icon(IconName::ChevronRight)
                            .accessibility_label("Next page")
                            .tooltip("Next page")
                            .disabled(self.loading || self.page_index + 1 >= count)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.turn_page(1, window, cx)),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("pdf-zoom-out")
                            .small()
                            .ghost()
                            .icon(IconName::Minus)
                            .accessibility_label("Zoom out")
                            .tooltip("Zoom out")
                            .disabled(self.zoom <= 0.75)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.set_zoom(this.zoom - 0.25, cx)),
                            ),
                    )
                    .child(
                        Button::new("pdf-fit")
                            .small()
                            .ghost()
                            .label(format!("{:.0}%", self.zoom * 100.))
                            .accessibility_label("Fit page width")
                            .tooltip("Fit page width")
                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(1., cx))),
                    )
                    .child(
                        Button::new("pdf-zoom-in")
                            .small()
                            .ghost()
                            .icon(IconName::Plus)
                            .accessibility_label("Zoom in")
                            .tooltip("Zoom in")
                            .disabled(self.zoom >= 2.5)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.set_zoom(this.zoom + 0.25, cx)),
                            ),
                    ),
            )
            .child(
                h_flex().gap_1().children(
                    [
                        ("pdf-browse", "Browse", Tool::Browse),
                        ("pdf-draw", "Draw", Tool::Draw),
                        ("pdf-highlight", "Highlight", Tool::Highlight),
                        ("pdf-note", "Note", Tool::Note),
                    ]
                    .map(|(id, label, tool)| {
                        Button::new(id)
                            .small()
                            .ghost()
                            .label(label)
                            .selected(self.tool == tool)
                            .disabled(!inkable)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.draft = None;
                                this.tool = tool;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("pdf-undo")
                            .small()
                            .ghost()
                            .icon(IconName::Undo)
                            .accessibility_label("Undo annotation on this page")
                            .tooltip("Undo annotation on this page")
                            .disabled(self.saving || self.page_marks().is_empty())
                            .on_click(cx.listener(|this, _, _, cx| this.undo(cx))),
                    )
                    .child(
                        Button::new("pdf-save-copy")
                            .small()
                            .outline()
                            .label("Save copy")
                            .disabled(self.document.is_none() || self.saving)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.save_copy(window, cx, None)),
                            ),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    fn render_body(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let controls = cx.theme().title_bar;
        let owner = cx.weak_entity();
        let page_owner = owner.clone();
        let page_bounds = self.page_bounds.clone();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let width = bounds.size.width;
                        if owner
                            .upgrade()
                            .is_some_and(|pdf| pdf.read(cx).viewport_width != width)
                        {
                            window.defer(cx, move |_, cx| {
                                _ = owner.update(cx, |this, cx| {
                                    this.viewport_width = width;
                                    cx.notify();
                                });
                            });
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .when_some(self.page.as_ref(), |body, page| {
                let padding = if compact { px(8.) } else { px(16.) };
                let width =
                    (self.viewport_width - padding * 2.).clamp(px(75.), px(800.)) * self.zoom;
                let page_points = page.points;
                let mouse_cursor = if self.tool == Tool::Browse {
                    CursorStyle::Arrow
                } else {
                    CursorStyle::Crosshair
                };
                body.child(
                    div()
                        .id("pdf-page-scroll")
                        .size_full()
                        .overflow_scroll()
                        .track_scroll(&self.viewport)
                        .scrollbar(&self.viewport, ScrollbarAxis::Both)
                        .child(
                            v_flex()
                                .min_w_full()
                                .w(width + padding * 2.)
                                .p(padding)
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .id("pdf-page")
                                        .relative()
                                        .w(width)
                                        .aspect_ratio(page.ratio)
                                        .flex_none()
                                        .overflow_hidden()
                                        .bg(rgb(0xffffff))
                                        .cursor(mouse_cursor)
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(Self::begin_mark),
                                        )
                                        .on_mouse_move(cx.listener(
                                            |this, event: &MouseMoveEvent, _, cx| {
                                                if event.pressed_button == Some(MouseButton::Left) {
                                                    this.extend_mark(event.position, cx);
                                                }
                                            },
                                        ))
                                        .on_mouse_up(
                                            MouseButton::Left,
                                            cx.listener(Self::finish_mark),
                                        )
                                        .on_mouse_up_out(
                                            MouseButton::Left,
                                            cx.listener(Self::finish_mark),
                                        )
                                        .child(
                                            img(page.image.clone())
                                                .size_full()
                                                .object_fit(ObjectFit::Fill),
                                        )
                                        .child(
                                            canvas(
                                                move |bounds, _, _| page_bounds.set(Some(bounds)),
                                                move |bounds, (), window, cx| {
                                                    if let Some(pdf) = page_owner.upgrade() {
                                                        let pdf = pdf.read(cx);
                                                        for annotation in pdf
                                                            .page_marks()
                                                            .iter()
                                                            .chain(pdf.draft.iter())
                                                        {
                                                            paint_mark(
                                                                annotation,
                                                                bounds,
                                                                page_points,
                                                                window,
                                                            );
                                                        }
                                                    }
                                                },
                                            )
                                            .absolute()
                                            .inset_0(),
                                        ),
                                )
                                .children(self.page_notes().map(|text| {
                                    div()
                                        .w(width)
                                        .text_sm()
                                        .px_2()
                                        .py_1()
                                        .border_1()
                                        .border_color(border)
                                        .rounded_sm()
                                        .bg(controls)
                                        .child(text.to_owned())
                                })),
                        ),
                )
            })
            .when(self.page.is_none(), |body| {
                body.child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p_4()
                        .text_sm()
                        .text_color(muted)
                        .child(self.error.clone().unwrap_or_else(|| "Loading PDF…".into())),
                )
            })
            .into_any_element()
    }

    fn render_status(&self, cx: &mut Context<Self>) -> AnyElement {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let controls = cx.theme().title_bar;
        h_flex()
            .min_h(px(28.))
            .px_3()
            .gap_2()
            .text_xs()
            .text_color(muted)
            .bg(controls)
            .border_t_1()
            .border_color(border)
            .when(self.is_dirty(), |bar| bar.child("Unsaved annotations"))
            .when_some(
                if self.saving {
                    Some("Saving PDF copy…".into())
                } else {
                    self.status.clone()
                },
                |bar, status| bar.child(div().min_w_0().truncate().child(status)),
            )
            .into_any_element()
    }
}

impl Render for PdfView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.visible {
            self.visible = true;
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                _ = owner.update(cx, |this, cx| {
                    if this.visible && !this.loading && this.page.is_none() {
                        this.load_page(this.page_index, window, cx);
                    }
                });
            });
        }
        let tray = cx.theme().sidebar;
        let compact = window.viewport_size().width < px(520.);
        v_flex()
            .id("pdf-view")
            .size_full()
            .min_h_0()
            .track_focus(&self.focus)
            .tab_stop(true)
            .bg(tray)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers != Modifiers::default() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "left" | "pageup" => this.turn_page(-1, window, cx),
                    "right" | "pagedown" => this.turn_page(1, window, cx),
                    "n" if this.page.is_some() && !this.saving => {
                        this.open_note((0.5, 0.5), window, cx)
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(self.render_toolbar(cx))
            .child(self.render_body(compact, cx))
            .when(
                self.saving || self.status.is_some() || self.is_dirty(),
                |view| view.child(self.render_status(cx)),
            )
    }
}

fn normalized(position: Point<Pixels>, bounds: Bounds<Pixels>) -> (f32, f32) {
    (
        ((position.x - bounds.origin.x) / bounds.size.width.max(px(1.))).clamp(0., 1.),
        ((position.y - bounds.origin.y) / bounds.size.height.max(px(1.))).clamp(0., 1.),
    )
}

fn paint_mark(
    mark: &Annotation,
    bounds: Bounds<Pixels>,
    page_points: (f32, f32),
    window: &mut Window,
) {
    let project =
        |(x, y): (f32, f32)| bounds.origin + point(bounds.size.width * x, bounds.size.height * y);
    match mark {
        Annotation::Ink(points) => {
            if let Some((&first, rest)) = points.split_first() {
                let mut path = PathBuilder::stroke(bounds.size.width * (INK_WIDTH / page_points.0));
                path.move_to(project(first));
                for &next in rest {
                    path.line_to(project(next));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(INK_COLOR));
                }
            }
        }
        Annotation::Highlight { start, end } => {
            let origin = project((start.0.min(end.0), start.1.min(end.1)));
            let end = project((start.0.max(end.0), start.1.max(end.1)));
            window.paint_quad(fill(
                Bounds::new(origin, size(end.x - origin.x, end.y - origin.y)),
                rgba(0xffff0059),
            ));
        }
        Annotation::Note { at, .. } => {
            let w = (NOTE_SIZE / page_points.0).min(1.);
            let h = (NOTE_SIZE / page_points.1).min(1.);
            let origin = project((at.0.min(1. - w), at.1.min(1. - h)));
            let marker = Bounds::new(origin, size(bounds.size.width * w, bounds.size.height * h));
            window.paint_quad(fill(marker, rgb(0xffd100)));
            for row in [0.28, 0.5, 0.72] {
                let line = origin + point(marker.size.width * 0.22, marker.size.height * row);
                window.paint_quad(fill(
                    Bounds::new(line, size(marker.size.width * 0.56, px(1.))),
                    rgb(0x8c5900),
                ));
            }
        }
    }
}
