use std::path::PathBuf;

use gpui_kit::*;
use serde::{Deserialize, Serialize};

use crate::terminal::TerminalPane;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    Right,
    Down,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedSplit {
    direction: SplitDirection,
    cwd: PathBuf,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedTab {
    cwd: PathBuf,
    #[serde(default)]
    split: Option<SavedSplit>,
    #[serde(default)]
    second_active: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TerminalLayout {
    visible: bool,
    active: usize,
    tabs: Vec<SavedTab>,
}

pub struct TerminalTab {
    pub first: Entity<TerminalPane>,
    pub second: Option<(SplitDirection, Entity<TerminalPane>)>,
    pub second_active: bool,
}

impl TerminalTab {
    pub fn active_pane(&self) -> &Entity<TerminalPane> {
        if self.second_active
            && let Some((_, pane)) = &self.second
        {
            return pane;
        }
        &self.first
    }

    pub fn close_pane(&mut self) -> bool {
        let Some((_, second)) = self.second.take() else {
            return false;
        };
        if !self.second_active {
            self.first = second;
        }
        self.second_active = false;
        true
    }
}

impl TerminalLayout {
    pub(crate) fn directories(&self) -> impl Iterator<Item = &PathBuf> {
        self.tabs.iter().flat_map(|tab| {
            std::iter::once(&tab.cwd).chain(tab.split.as_ref().map(|split| &split.cwd))
        })
    }
}

#[derive(Default)]
pub struct TerminalPanel {
    pub visible: bool,
    pub tabs: Vec<TerminalTab>,
    pub active: usize,
    pub scroll: ScrollHandle,
}

impl TerminalPanel {
    pub fn restore(layout: TerminalLayout, cx: &mut App) -> Self {
        let tabs: Vec<_> = layout
            .tabs
            .into_iter()
            .map(|tab| TerminalTab {
                first: cx.new(|cx| TerminalPane::new(tab.cwd, cx)),
                second: tab.split.map(|split| {
                    (
                        split.direction,
                        cx.new(|cx| TerminalPane::new(split.cwd, cx)),
                    )
                }),
                second_active: tab.second_active,
            })
            .collect();
        Self {
            visible: layout.visible && !tabs.is_empty(),
            active: layout.active.min(tabs.len().saturating_sub(1)),
            tabs,
            ..Self::default()
        }
    }

    pub fn snapshot(&self, cx: &App) -> TerminalLayout {
        TerminalLayout {
            visible: self.visible,
            active: self.active,
            tabs: self
                .tabs
                .iter()
                .map(|tab| SavedTab {
                    cwd: tab.first.read(cx).cwd(),
                    split: tab.second.as_ref().map(|(direction, pane)| SavedSplit {
                        direction: *direction,
                        cwd: pane.read(cx).cwd(),
                    }),
                    second_active: tab.second_active,
                })
                .collect(),
        }
    }

    pub fn add_tab(&mut self, cwd: PathBuf, cx: &mut App) {
        self.active = self.tabs.len();
        self.tabs.push(TerminalTab {
            first: cx.new(|cx| TerminalPane::new(cwd, cx)),
            second: None,
            second_active: false,
        });
        self.visible = true;
    }

    pub fn close_tab(&mut self) {
        if self.tabs.get(self.active).is_some() {
            self.tabs.remove(self.active);
        }
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
        self.visible = !self.tabs.is_empty();
    }

    pub fn focus_active(&self, window: &mut Window, cx: &mut App) {
        if let Some(tab) = self.tabs.get(self.active) {
            let focus = tab.active_pane().focus_handle(cx);
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
    }
}
