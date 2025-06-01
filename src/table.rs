//! Plain text tables for the terminal: the first column to the left, the rest to the right,
//! two spaces between, no trailing blanks.

/// A table built row by row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    /// Columns after the first that hold text rather than figures, set to the left.
    left: Vec<usize>,
}

impl Table {
    /// A table with the given column headings.
    pub fn new(header: &[&str]) -> Table {
        Table {
            header: header.iter().map(|h| h.to_string()).collect(),
            rows: Vec::new(),
            left: Vec::new(),
        }
    }

    /// Set these columns to the left, for text such as notes and remarks.
    pub fn text_columns(mut self, columns: &[usize]) -> Table {
        self.left.extend_from_slice(columns);
        self
    }

    /// Add a row; it must have one cell per heading.
    pub fn row(&mut self, cells: Vec<String>) {
        assert_eq!(
            cells.len(),
            self.header.len(),
            "a row must match the header"
        );
        self.rows.push(cells);
    }

    /// The number of rows below the header.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// True when only the header is there.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The table as text with a closing newline.
    pub fn render(&self) -> String {
        let n = self.header.len();
        let mut widths = vec![0; n];
        for line in std::iter::once(&self.header).chain(&self.rows) {
            for (w, cell) in widths.iter_mut().zip(line) {
                *w = (*w).max(cell.chars().count());
            }
        }
        let mut out = String::new();
        for line in std::iter::once(&self.header).chain(&self.rows) {
            let mut text = String::new();
            for (i, (cell, w)) in line.iter().zip(&widths).enumerate() {
                if i > 0 {
                    text.push_str("  ");
                }
                let pad = w - cell.chars().count();
                if i == 0 || self.left.contains(&i) {
                    text.push_str(cell);
                    text.push_str(&" ".repeat(pad));
                } else {
                    text.push_str(&" ".repeat(pad));
                    text.push_str(cell);
                }
            }
            out.push_str(text.trim_end());
            out.push('\n');
        }
        out
    }
}

/// Lines of "name: value", with the values lined up after the longest name.
pub fn pairs(rows: &[(&str, String)]) -> String {
    let w = rows
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    for (k, v) in rows {
        out.push_str(k);
        out.push(':');
        out.push_str(&" ".repeat(w - k.chars().count() + 1));
        out.push_str(v);
        out.push('\n');
    }
    out
}
