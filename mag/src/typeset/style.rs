use std::cell::Cell;

thread_local! {
    static STYLE: Cell<Style> = const { Cell::new(Style::Classic) };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Classic,
    Book,
}

impl Style {
    pub fn of(typesetting: Option<&str>) -> Self {
        match typesetting.map(str::trim) {
            Some("book") => Self::Book,
            _ => Self::Classic,
        }
    }
}

pub struct Reset(Style);

impl Drop for Reset {
    fn drop(&mut self) {
        STYLE.with(|cell| cell.set(self.0));
    }
}

pub fn scoped(style: Style) -> Reset {
    let previous = STYLE.with(|cell| {
        let prev = cell.get();
        cell.set(style);
        prev
    });
    Reset(previous)
}

pub fn set(style: Style) {
    STYLE.with(|cell| cell.set(style));
}

pub fn current() -> Style {
    STYLE.with(Cell::get)
}
