use crate::support::width::{byte_index_at_char, char_count, display_col_at_char};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextInput {
    pub value: String,
    pub cursor: usize, // char index
}

impl TextInput {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        let cursor = char_count(&value);
        Self { value, cursor }
    }
    pub fn set(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor = char_count(&self.value);
    }
    pub fn clamp(&mut self) {
        let len = char_count(&self.value);
        if self.cursor > len {
            self.cursor = len;
        }
    }
    pub fn insert(&mut self, c: char) {
        if c == '\n' || c == '\r' {
            return;
        }
        self.clamp();
        let byte = byte_index_at_char(&self.value, self.cursor);
        self.value.insert(byte, c);
        self.cursor += 1;
    }
    pub fn backspace(&mut self) {
        self.clamp();
        if self.cursor == 0 {
            return;
        }
        let start = byte_index_at_char(&self.value, self.cursor - 1);
        let end = byte_index_at_char(&self.value, self.cursor);
        if start < end && end <= self.value.len() {
            self.value.replace_range(start..end, "");
            self.cursor -= 1;
        }
    }
    pub fn delete(&mut self) {
        self.clamp();
        let len = char_count(&self.value);
        if self.cursor >= len {
            return;
        }
        let start = byte_index_at_char(&self.value, self.cursor);
        let end = byte_index_at_char(&self.value, self.cursor + 1);
        if start < end && end <= self.value.len() {
            self.value.replace_range(start..end, "");
        }
    }
    pub fn left(&mut self) {
        self.clamp();
        self.cursor = self.cursor.saturating_sub(1);
    }
    pub fn right(&mut self) {
        self.clamp();
        let len = char_count(&self.value);
        if self.cursor < len {
            self.cursor += 1;
        }
    }
    pub fn home(&mut self) {
        self.cursor = 0;
    }
    pub fn end(&mut self) {
        self.cursor = char_count(&self.value);
    }
    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
    }
    pub fn cursor_display_col(&self) -> usize {
        display_col_at_char(&self.value, self.cursor.min(char_count(&self.value)))
    }
}
