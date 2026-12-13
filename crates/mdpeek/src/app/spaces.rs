use gpui_kit::component::{input::InputEvent, menu::PopupMenuItem};

use super::*;
use crate::{
    settings::{SpaceState, document_position_key},
    terminal::TerminalPane,
    terminal_panel::{SplitDirection, TerminalPanel},
};

pub(super) struct LiveSpace {
    pub name: String,
    pub root_dir: Option<PathBuf>,
    pub sidebar_visible: bool,
    pub documents: Vec<Entity<DocumentView>>,
    pub closed_paths: Vec<PathBuf>,
    pub active: usize,
    pub navigation_history: Vec<PathBuf>,
    pub navigation_index: usize,
    pub terminal: TerminalPanel,
}

impl Default for LiveSpace {
    fn default() -> Self {
        Self {
            name: SpaceState::default().name,
            root_dir: None,
            sidebar_visible: false,
            documents: Vec::new(),
            closed_paths: Vec::new(),
            active: 0,
            navigation_history: Vec::new(),
            navigation_index: 0,
            terminal: TerminalPanel::default(),
        }
    }
}

impl LiveSpace {
    pub fn snapshot(&self, cx: &App) -> SpaceState {
        let mut active = 0;
        let mut open_paths = Vec::new();
        let mut document_positions = std::collections::BTreeMap::new();
        for (index, document) in self.documents.iter().enumerate() {
            let document = document.read(cx);
            if let Some(path) = &document.path {
                if index == self.active {
                    active = open_paths.len();
                }
                document_positions
                    .insert(document_position_key(path), document.reading_position(cx));
                open_paths.push(path.clone());
            }
        }
        SpaceState {
            name: self.name.clone(),
            root_dir: self.root_dir.clone(),
            sidebar_visible: self.sidebar_visible,
            open_paths,
            active,
            terminal: self.terminal.snapshot(cx),
            document_positions,
        }
    }
}

pub(super) enum OtherSpace {
    Saved(SpaceState),
    Live(LiveSpace),
}

impl OtherSpace {
    fn name(&self) -> &str {
        match self {
            Self::Saved(space) => &space.name,
            Self::Live(space) => &space.name,
        }
    }

    pub fn snapshot(&self, cx: &App) -> SpaceState {
        match self {
            Self::Live(space) => space.snapshot(cx),
            Self::Saved(space) => space.clone(),
        }
    }

    pub fn documents(&self) -> &[Entity<DocumentView>] {
        match self {
            Self::Saved(_) => &[],
            Self::Live(space) => &space.documents,
        }
    }
}

impl Mdpeek {
    pub(super) fn restore_space(
        &mut self,
        saved: SpaceState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.space = LiveSpace {
            name: saved.name,
            sidebar_visible: saved.sidebar_visible,
            root_dir: saved.root_dir.filter(|root| root.is_dir()),
            terminal: TerminalPanel::restore(saved.terminal, cx),
            ..LiveSpace::default()
        };
        let active_path = saved
            .open_paths
            .get(saved.active)
            .map(|path| file_identity(path));
        let positions = saved.document_positions.clone();
        let was_restoring = std::mem::replace(&mut self.restoring, true);
        for path in unique_existing_files(saved.open_paths) {
            let position = positions.get(&document_position_key(&path)).copied();
            self.open_path(path.clone(), window, cx);
            if let (Some(position), Some(index)) =
                (position, self.document_index(&file_identity(&path), cx))
            {
                self.space.documents[index].update(cx, |document, cx| {
                    document.restore_position(position, cx);
                });
            }
        }
        self.restoring = was_restoring;
        self.space.active = active_path
            .as_deref()
            .and_then(|path| self.document_index(path, cx))
            .unwrap_or_else(|| {
                saved
                    .active
                    .min(self.space.documents.len().saturating_sub(1))
            });
    }

    pub(super) fn refresh_space(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self
            .space
            .root_dir
            .as_deref()
            .map(build_file_items)
            .unwrap_or_default();
        self.tree_state
            .update(cx, |tree, cx| tree.set_items(items, cx));
        self.tab_scroll = ScrollHandle::new();
        self.tab_layout = None;
        self.search_results.clear();
        self.clear_status(cx);
        self.reload_externally_changed(window, cx);
        self.sync_explorer_selection(cx);
        self.focus_active(window, cx);
    }

    fn switch_space(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index == self.active_space || index > self.other_spaces.len() {
            return;
        }
        let going_to = index - usize::from(index > self.active_space);
        let selected = self.other_spaces.remove(going_to);
        let previous = std::mem::take(&mut self.space);
        let old_index = self.active_space - usize::from(index < self.active_space);
        self.other_spaces
            .insert(old_index, OtherSpace::Live(previous));
        self.activate_space(selected, index, window, cx);
    }

    fn activate_space(
        &mut self,
        selected: OtherSpace,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_space = index;
        match selected {
            OtherSpace::Saved(saved) => self.restore_space(saved, window, cx),
            OtherSpace::Live(space) => self.space = space,
        }
        self.refresh_space(window, cx);
        self.persist(cx);
    }

    fn next_space_name(&self) -> String {
        (1..)
            .map(|number| format!("Space {number}"))
            .find(|name| {
                self.space.name != *name
                    && self.other_spaces.iter().all(|space| space.name() != name)
            })
            .expect("a new Space name")
    }

    pub(super) fn edit_space_name(
        &mut self,
        create: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let suggested = if create {
            self.next_space_name()
        } else {
            self.space.name.clone()
        };
        let input = cx.new(|cx| InputState::new(window, cx).default_value(suggested.clone()));
        let submit = move |this: &mut Self,
                           value: SharedString,
                           window: &mut Window,
                           cx: &mut Context<Self>| {
            let value = value.trim();
            let name = if value.is_empty() {
                suggested.clone()
            } else {
                value.to_owned()
            };
            window.close_dialog(cx);
            if create {
                let previous = std::mem::replace(
                    &mut this.space,
                    LiveSpace {
                        name,
                        ..LiveSpace::default()
                    },
                );
                this.other_spaces
                    .insert(this.active_space, OtherSpace::Live(previous));
                this.active_space = this.other_spaces.len();
                this.reading_mode = false;
                this.focus_mode = false;
                this.refresh_space(window, cx);
            } else {
                this.space.name = name;
            }
            this.persist(cx);
            cx.notify();
        };
        cx.subscribe_in(&input, window, {
            let submit = submit.clone();
            move |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    submit(this, input.read(cx).value(), window, cx);
                }
            }
        })
        .detach();
        let owner = cx.weak_entity();
        let focus = input.focus_handle(cx);
        window.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            let input = input.clone();
            let submit = submit.clone();
            dialog
                .title(if create { "New Space" } else { "Rename Space" })
                .w(px(360.))
                .content(move |content, _, _| {
                    let owner = owner.clone();
                    let field = input.clone();
                    let submit = submit.clone();
                    content.child(
                        v_flex()
                            .gap_3()
                            .p_4()
                            .child(Input::new(&input).aria_label("Space name"))
                            .child(
                                h_flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("space-cancel")
                                            .outline()
                                            .label("Cancel")
                                            .on_click(|_, window, cx| window.close_dialog(cx)),
                                    )
                                    .child(
                                        Button::new("space-submit")
                                            .primary()
                                            .label(if create { "Create" } else { "Rename" })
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

    fn remove_space(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.other_spaces.is_empty() {
            return;
        }
        if self
            .space
            .documents
            .iter()
            .any(|doc| doc.read(cx).is_dirty())
        {
            self.set_status(
                "Save or close the edited documents before removing this Space.",
                cx,
            );
            return;
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            &format!("Remove {}?", self.space.name),
            Some("The Space’s tabs and terminals will close. Your files will stay on disk."),
            &["Cancel", "Remove"],
            cx,
        );
        let expected = self.active_space;
        cx.spawn_in(window, async move |this, window| {
            if answer.await != Ok(1) {
                return;
            }
            _ = this.update_in(window, |this, window, cx| {
                if this.active_space != expected
                    || this.other_spaces.is_empty()
                    || this
                        .space
                        .documents
                        .iter()
                        .any(|doc| doc.read(cx).is_dirty())
                {
                    return;
                }
                let index = expected.min(this.other_spaces.len() - 1);
                let next = this.other_spaces.remove(index);
                this.activate_space(next, index, window, cx);
            });
        })
        .detach();
    }

    pub(super) fn render_spaces(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        Button::new("workspace-spaces")
            .ghost()
            .compact()
            .icon(IconName::LayoutDashboard)
            .accessibility_label(format!("Spaces, active: {}", self.space.name))
            .tooltip("Switch or manage Spaces")
            .when(
                width >= px(680.) && (self.space.sidebar_visible || !self.other_spaces.is_empty()),
                |button| {
                    button
                        .child(
                            div()
                                .max_w(px(110.))
                                .truncate()
                                .child(self.space.name.clone()),
                        )
                        .child(IconName::ChevronDown)
                },
            )
            .dropdown_menu(move |menu, _, cx| {
                let Some(app) = owner.upgrade() else {
                    return menu;
                };
                let app = app.read(cx);
                let mut others = app.other_spaces.iter();
                let mut menu = menu.label("Spaces");
                for index in 0..=app.other_spaces.len() {
                    let checked = index == app.active_space;
                    let name = if checked {
                        &app.space.name
                    } else {
                        others.next().unwrap().name()
                    };
                    let owner = owner.clone();
                    menu = menu.item(
                        PopupMenuItem::new(name.to_owned())
                            .checked(checked)
                            .on_click(move |_, window, cx| {
                                _ = owner
                                    .update(cx, |this, cx| this.switch_space(index, window, cx));
                            }),
                    );
                }
                let create = owner.clone();
                let rename = owner.clone();
                let remove = owner.clone();
                menu.separator()
                    .item(
                        PopupMenuItem::new("New Space…").on_click(move |_, window, cx| {
                            _ = create
                                .update(cx, |this, cx| this.edit_space_name(true, window, cx));
                        }),
                    )
                    .item(
                        PopupMenuItem::new("Rename Space…").on_click(move |_, window, cx| {
                            _ = rename
                                .update(cx, |this, cx| this.edit_space_name(false, window, cx));
                        }),
                    )
                    .item(
                        PopupMenuItem::new("Remove Space…")
                            .disabled(app.other_spaces.is_empty())
                            .on_click(move |_, window, cx| {
                                _ = remove.update(cx, |this, cx| this.remove_space(window, cx));
                            }),
                    )
            })
    }

    fn terminal_cwd(&self, cx: &App) -> PathBuf {
        self.space
            .root_dir
            .clone()
            .or_else(|| {
                self.active_document().and_then(|doc| {
                    doc.read(cx)
                        .path
                        .as_deref()?
                        .parent()
                        .map(StdPath::to_path_buf)
                })
            })
            .or_else(std::env::home_dir)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default()
    }

    pub(super) fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.space.terminal.visible && !self.distraction_free() {
            self.space.terminal.visible = false;
            self.focus_active(window, cx);
        } else {
            self.reading_mode = false;
            self.focus_mode = false;
            if self.space.terminal.tabs.is_empty() {
                self.new_terminal(window, cx);
                return;
            }
            self.space.terminal.visible = true;
            self.space.terminal.focus_active(window, cx);
        }
        self.persist(cx);
        cx.notify();
    }

    fn new_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cwd = self.terminal_cwd(cx);
        self.space.terminal.add_tab(cwd, cx);
        self.terminal_changed(window, cx);
    }

    fn terminal_changed(&self, window: &mut Window, cx: &mut Context<Self>) {
        let panel = &self.space.terminal;
        if panel.visible {
            panel.scroll.scroll_to_item(panel.active);
            panel.focus_active(window, cx);
        } else {
            self.focus_active(window, cx);
        }
        self.persist(cx);
        cx.notify();
    }

    fn split_terminal(
        &mut self,
        direction: SplitDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let panel = &mut self.space.terminal;
        if let Some(tab) = panel.tabs.get_mut(panel.active)
            && tab.second.is_none()
        {
            let cwd = tab.first.read(cx).cwd();
            tab.second = Some((direction, cx.new(|cx| TerminalPane::new(cwd, cx))));
            tab.second_active = true;
            self.terminal_changed(window, cx);
        }
    }

    fn select_terminal_pane(&mut self, second: bool, cx: &mut Context<Self>) {
        let panel = &mut self.space.terminal;
        if let Some(tab) = panel.tabs.get_mut(panel.active)
            && tab.second_active != second
        {
            tab.second_active = second;
            self.persist(cx);
            cx.notify();
        }
    }

    fn close_terminal(&mut self, pane: bool, window: &mut Window, cx: &mut Context<Self>) {
        let panel = &mut self.space.terminal;
        if !pane
            || !panel
                .tabs
                .get_mut(panel.active)
                .is_some_and(|tab| tab.close_pane())
        {
            panel.close_tab();
        }
        self.terminal_changed(window, cx);
    }

    fn restart_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let panel = &mut self.space.terminal;
        if let Some(tab) = panel.tabs.get_mut(panel.active) {
            let cwd = tab.active_pane().read(cx).cwd();
            let pane = cx.new(|cx| TerminalPane::new(cwd, cx));
            if let (true, Some((_, second))) = (tab.second_active, &mut tab.second) {
                *second = pane;
            } else {
                tab.first = pane;
            }
            self.terminal_changed(window, cx);
        }
    }

    pub(super) fn render_terminal(
        &self,
        height: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let panel = &self.space.terminal;
        let theme = cx.theme();
        let border = theme.border;
        let primary = theme.primary;
        let active = panel.tabs.get(panel.active);
        let split = active.is_some_and(|tab| tab.second.is_some());
        let owner = cx.weak_entity();
        let close_pane = owner.clone();
        let close_tab = owner.clone();
        let focus_pane = owner.clone();
        let restart = owner.clone();
        let split_down = owner.clone();
        let pane =
            |pane: &Entity<TerminalPane>, second: bool, selected: bool, cx: &mut Context<Self>| {
                div()
                    .id(("terminal-split", usize::from(second)))
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .border_t_1()
                    .border_color(if selected && split { primary } else { border })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                            this.select_terminal_pane(second, cx);
                        }),
                    )
                    .child(pane.clone())
            };
        v_flex()
            .id("terminal-panel")
            .mt_1()
            .h((height * 0.43).min(px(420.)))
            .min_h(px(105.))
            .flex_none()
            .overflow_hidden()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(border)
            .bg(theme.title_bar)
            .child(
                h_flex()
                    .flex_none()
                    .min_w_0()
                    .px_1()
                    .gap_1()
                    .child(
                        TabBar::new("terminal-tabs")
                            .small()
                            .flex_1()
                            .min_w_0()
                            .track_scroll(&panel.scroll)
                            .selected_index(panel.active)
                            .on_click(cx.listener(|this, index: &usize, window, cx| {
                                this.space.terminal.active = *index;
                                this.terminal_changed(window, cx);
                            }))
                            .children(panel.tabs.iter().enumerate().map(|(index, _)| {
                                Tab::new().child(format!("Shell {}", index + 1))
                            })),
                    )
                    .child(
                        Button::new("terminal-new")
                            .small()
                            .ghost()
                            .icon(IconName::Plus)
                            .accessibility_label("New terminal tab")
                            .tooltip("New terminal tab")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.new_terminal(window, cx)),
                            ),
                    )
                    .child(
                        Button::new("terminal-options")
                            .small()
                            .ghost()
                            .icon(IconName::Ellipsis)
                            .accessibility_label("Terminal actions")
                            .tooltip("Terminal actions")
                            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                                let split_right = owner.clone();
                                let split_down = split_down.clone();
                                let close_pane = close_pane.clone();
                                let close_tab = close_tab.clone();
                                let focus_pane = focus_pane.clone();
                                let restart = restart.clone();
                                menu.item(
                                    PopupMenuItem::new("Split right").disabled(split).on_click(
                                        move |_, window, cx| {
                                            _ = split_right.update(cx, |this, cx| {
                                                this.split_terminal(
                                                    SplitDirection::Right,
                                                    window,
                                                    cx,
                                                )
                                            });
                                        },
                                    ),
                                )
                                .item(PopupMenuItem::new("Split down").disabled(split).on_click(
                                    move |_, window, cx| {
                                        _ = split_down.update(cx, |this, cx| {
                                            this.split_terminal(SplitDirection::Down, window, cx)
                                        });
                                    },
                                ))
                                .item(
                                    PopupMenuItem::new("Focus other pane")
                                        .disabled(!split)
                                        .on_click(move |_, window, cx| {
                                            _ = focus_pane.update(cx, |this, cx| {
                                                let panel = &mut this.space.terminal;
                                                if let Some(tab) = panel.tabs.get_mut(panel.active)
                                                {
                                                    tab.second_active = !tab.second_active;
                                                    this.terminal_changed(window, cx);
                                                }
                                            });
                                        }),
                                )
                                .separator()
                                .item(PopupMenuItem::new("Restart shell").on_click(
                                    move |_, window, cx| {
                                        _ = restart.update(cx, |this, cx| {
                                            this.restart_terminal(window, cx)
                                        });
                                    },
                                ))
                                .item(PopupMenuItem::new("Close pane").disabled(!split).on_click(
                                    move |_, window, cx| {
                                        _ = close_pane.update(cx, |this, cx| {
                                            this.close_terminal(true, window, cx)
                                        });
                                    },
                                ))
                                .item(
                                    PopupMenuItem::new("Close terminal tab").on_click(
                                        move |_, window, cx| {
                                            _ = close_tab.update(cx, |this, cx| {
                                                this.close_terminal(false, window, cx)
                                            });
                                        },
                                    ),
                                )
                            }),
                    )
                    .child(
                        Button::new("terminal-hide")
                            .small()
                            .ghost()
                            .icon(IconName::Close)
                            .accessibility_label("Hide terminal")
                            .tooltip("Hide terminal (Ctrl+Shift+Backtick)")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.toggle_terminal(window, cx)),
                            ),
                    ),
            )
            .when_some(active, |surface, tab| {
                let first = pane(&tab.first, false, !tab.second_active, cx);
                let mut body = div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .gap(px(1.))
                    .bg(border);
                if let Some((direction, second)) = &tab.second {
                    body = body
                        .when(matches!(direction, SplitDirection::Down), |body| {
                            body.flex_col()
                        })
                        .child(first)
                        .child(pane(second, true, tab.second_active, cx));
                } else {
                    body = body.child(first);
                }
                surface.child(body)
            })
    }
}
