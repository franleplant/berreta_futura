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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_local_styles_never_leak_across_threads_and_restore_on_drop() {
        assert_eq!(current(), Style::Classic);
        {
            let _outer = scoped(Style::Book);
            assert_eq!(current(), Style::Book);
            {
                let _inner = scoped(Style::Classic);
                assert_eq!(current(), Style::Classic);
            }
            assert_eq!(current(), Style::Book);
        }
        assert_eq!(current(), Style::Classic);

        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|idx| {
                    scope.spawn(move || {
                        let target = if idx % 2 == 0 {
                            Style::Book
                        } else {
                            Style::Classic
                        };
                        for _ in 0..500 {
                            let _guard = scoped(target);
                            std::thread::yield_now();
                            assert_eq!(current(), target);
                        }
                        assert_eq!(current(), Style::Classic);
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
        });
    }
}
