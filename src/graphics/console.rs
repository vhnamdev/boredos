use core::fmt::{self, Write};

use crate::drivers::framebuffer::{Color, FramebufferDriver};

use super::font::{self, CELL_HEIGHT, CELL_WIDTH};

pub struct Console<'a> {
    display: &'a mut FramebufferDriver,

    column: usize,
    row: usize,

    columns: usize,
    rows: usize,

    foreground: Color,
    background: Color,
}

impl<'a> Console<'a> {
    pub fn new(
        display: &'a mut FramebufferDriver,
        foreground: Color,
        background: Color,
    ) -> Option<Self> {
        let columns = display.width() / CELL_WIDTH;
        let rows = display.height() / CELL_HEIGHT;

        if columns == 0 || rows == 0 {
            return None;
        }

        display.clear(background);

        Some(Self {
            display,

            column: 0,
            row: 0,

            columns,
            rows,

            foreground,
            background,
        })
    }

    pub fn set_color(&mut self, color: Color) {
        self.foreground = color;
    }

    pub fn clear(&mut self) {
        self.display.clear(self.background);

        self.column = 0;
        self.row = 0;
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.columns, self.rows)
    }

    fn newline(&mut self) {
        self.column = 0;
        self.row += 1;

        if self.row >= self.rows {
            self.display.scroll_up(CELL_HEIGHT, self.background);

            self.row = self.rows - 1;
        }
    }

    pub fn write_char(&mut self, character: char) {
        match character {
            '\n' => {
                self.newline();
                return;
            }

            '\r' => {
                self.column = 0;
                return;
            }

            '\t' => {
                let spaces = 4 - self.column % 4;

                for _ in 0..spaces {
                    self.write_char(' ');
                }

                return;
            }

            _ => {}
        }

        // Wrap text to the next line.
        if self.column >= self.columns {
            self.newline();
        }

        let x = self.column * CELL_WIDTH;
        let y = self.row * CELL_HEIGHT;

        font::draw_char(
            self.display,
            character,
            x,
            y,
            self.foreground,
            self.background,
        );

        self.column += 1;
    }
}

impl Write for Console<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for character in text.chars() {
            self.write_char(character);
        }

        Ok(())
    }
}
