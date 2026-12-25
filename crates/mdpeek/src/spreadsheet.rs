use std::{collections::HashMap, fs::File, io::BufReader, path::Path};

use anyhow::{Context as _, Result, ensure};
use calamine::{Data, DataRef, Reader, Xlsx};
use gpui_kit::component::{
    ActiveTheme as _,
    table::{Column, TableDelegate, TableState},
};
use gpui_kit::{prelude::FluentBuilder as _, *};

const MAX_CELLS: usize = 500_000;
const MAX_CELL_BYTES: usize = 32 * 1024 * 1024;
const MAX_WORKBOOK_BYTES: u64 = 64 * 1024 * 1024;

pub struct Workbook {
    file: Xlsx<BufReader<File>>,
    pub names: Vec<String>,
}

impl Workbook {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        ensure!(
            file.metadata()?.len() <= MAX_WORKBOOK_BYTES,
            "workbook is too large to open"
        );
        let mut archive = zip::ZipArchive::new(BufReader::new(file))?;
        ensure!(
            archive.len() <= 10_000,
            "workbook contains too many entries"
        );
        let mut size = 0u64;
        for index in 0..archive.len() {
            // Streaming ZIP entries still carry their sizes in the central directory.
            size = size.saturating_add(archive.by_index_raw(index)?.size());
            ensure!(size <= MAX_WORKBOOK_BYTES, "workbook is too large to open");
        }
        let file = Xlsx::new(archive.into_inner())?;
        let names = file.sheet_names().to_vec();
        ensure!(!names.is_empty(), "workbook has no worksheets");
        Ok(Self { file, names })
    }

    pub fn sheet(&mut self, index: usize) -> Result<Sheet> {
        let name = &self.names[index];
        let mut reader = self
            .file
            .worksheet_cells_reader(name)
            .with_context(|| format!("Could not read worksheet {name}"))?;
        let mut sheet = Sheet::default();
        while let Some(cell) = reader.next_cell()? {
            let (row, column) = cell.get_position();
            let value = match cell.get_value() {
                DataRef::Empty => continue,
                DataRef::DateTime(date) => date
                    .as_datetime()
                    .map_or_else(|| date.to_string(), |value| value.to_string()),
                value => Data::from(value.clone()).to_string(),
            };
            sheet.insert(row as usize, column as usize, value)?;
        }
        Ok(sheet)
    }
}

pub struct Sheet {
    cells: HashMap<(usize, usize), SharedString>,
    rows: usize,
    columns: usize,
    bytes: usize,
    pub zoom: f32,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            cells: HashMap::new(),
            rows: 0,
            columns: 0,
            bytes: 0,
            zoom: 1.,
        }
    }
}

impl Sheet {
    pub(crate) fn web_rows(&self) -> Vec<Vec<&str>> {
        let cols = self.columns.min(256);
        (0..self.rows.min(100_000 / cols.max(1)))
            .map(|r| {
                (0..cols)
                    .map(|c| self.cells.get(&(r, c)).map_or("", |v| v.as_ref()))
                    .collect()
            })
            .collect()
    }
    pub(crate) fn dimensions(&self) -> (usize, usize) {
        (self.rows, self.columns)
    }

    pub fn delimited(source: &str, delimiter: u8) -> Result<Self> {
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .flexible(true)
            .has_headers(false)
            .from_reader(source.as_bytes());
        let mut sheet = Self::default();
        for (row, record) in reader.records().enumerate() {
            for (column, value) in record?.iter().enumerate() {
                sheet.insert(row, column, value)?;
            }
        }
        Ok(sheet)
    }

    fn insert(&mut self, row: usize, column: usize, value: impl AsRef<str>) -> Result<()> {
        let value = value.as_ref();
        ensure!(
            column < 16_384 && row < 1_048_576,
            "worksheet exceeds Excel's row or column limit"
        );
        self.rows = self.rows.max(row + 1);
        self.columns = self.columns.max(column + 1);
        if !value.is_empty() {
            self.bytes += value.len();
            ensure!(
                self.cells.len() < MAX_CELLS && self.bytes <= MAX_CELL_BYTES,
                "worksheet is too large to preview"
            );
            self.cells.insert((row, column), value.to_owned().into());
        }
        Ok(())
    }

    fn cell(&self, row: usize, column: usize) -> SharedString {
        if column == 0 {
            (row + 1).to_string().into()
        } else {
            self.cells
                .get(&(row, column - 1))
                .cloned()
                .unwrap_or_default()
        }
    }
}

impl TableDelegate for Sheet {
    fn columns_count(&self, _: &App) -> usize {
        self.columns + 1
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows
    }

    fn column(&self, index: usize, _: &App) -> Column {
        if index == 0 {
            return Column::new("row", "#")
                .width(px(64.))
                .fixed_left()
                .text_right();
        }
        let mut letters = Vec::new();
        let mut number = index;
        while number != 0 {
            number -= 1;
            letters.push(char::from(b'A' + (number % 26) as u8));
            number /= 26;
        }
        let label: String = letters.into_iter().rev().collect();
        Column::new(label.clone(), label).width(px(144.))
    }

    fn render_td(
        &mut self,
        row: usize,
        column: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .truncate()
            .text_size(px(13. * self.zoom))
            .when(column == 0, |cell| {
                cell.text_color(cx.theme().muted_foreground)
            })
            .child(self.cell(row, column))
    }

    fn cell_label(&self, row: usize, column: usize, _: &App) -> Option<SharedString> {
        Some(self.cell(row, column))
    }
}

#[cfg(test)]
mod tests {
    use super::Sheet;

    #[test]
    fn csv_preserves_quoted_and_ragged_cells() {
        let sheet = Sheet::delimited("﻿Name,Notes\r\nA,\"x,y\nnext\"\r\nB,,end", b',').unwrap();
        assert_eq!((sheet.rows, sheet.columns), (3, 3));
        assert_eq!(sheet.cell(0, 1).as_ref(), "Name");
        assert_eq!(sheet.cell(1, 2).as_ref(), "x,y\nnext");
        assert_eq!(sheet.cell(2, 2).as_ref(), "");
        assert_eq!(sheet.cell(2, 3).as_ref(), "end");
    }
}
