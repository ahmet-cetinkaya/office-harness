// SPDX-License-Identifier: AGPL-3.0-or-later

/// The character that starts a command of an agent CLI, such as `/model`.
const COMMAND_START: char = '/';
const ESCAPE: char = '\u{1b}';
const BACKSPACE: char = '\u{8}';
const DELETE: char = '\u{7f}';
/// Ctrl+C and Ctrl+U: the keys that clear a CLI's input line.
const LINE_CLEARING_KEYS: [char; 2] = ['\u{3}', '\u{15}'];
/// Ctrl+W, the key that erases the word before the cursor. With Alt,
/// Backspace does the same.
const WORD_ERASE: char = '\u{17}';
const ENTER: char = '\r';
/// Ctrl+J: the agent CLIs add a line to the message with it and send nothing.
const LINE_BREAK: char = '\n';
/// Before Enter, `claude` takes it for a line break too. A CLI that sends the
/// line instead only holds directives until the next Enter.
const LINE_BREAK_ESCAPE: char = '\\';
const PASTE_START: &str = "200";
const PASTE_END: &str = "201";
/// The last characters of the escape sequences a terminal sends for a
/// gained or lost focus and for a mouse report: they edit no text.
const NON_EDITING_FINALS: [char; 4] = ['I', 'O', 'M', 'm'];

/// Where the reading stands inside an escape sequence, which may be split
/// across two inputs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Escape {
    #[default]
    None,
    /// After the escape character.
    Started,
    /// Inside `ESC [`, with the parameters read so far.
    ControlSequence(String),
    /// After `ESC O`: one more character ends it.
    SingleShift,
}

/// What the characters that a person typed say about the input line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum LineContent {
    /// None, or only blanks. The line may still hold something, such as an
    /// earlier line that an arrow key brought back.
    #[default]
    Unseen,
    /// `/` and what may be the name of a command so far.
    CommandName,
    /// A command of the program, past its name.
    Command,
    Text,
}

impl LineContent {
    fn with(self, character: char) -> Self {
        let is_blank = character.is_whitespace();
        match self {
            Self::Unseen if is_blank => Self::Unseen,
            Self::Unseen if character == COMMAND_START => Self::CommandName,
            Self::CommandName if is_blank => Self::Command,
            // No command has a second `/` in its name: this is a path.
            Self::CommandName if character == COMMAND_START => Self::Text,
            Self::Unseen => Self::Text,
            seen => seen,
        }
    }
}

/// Where the characters that a person typed are blanks and where they are
/// words, without the characters themselves: enough to know what an erase
/// key leaves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct TypedShape {
    is_blank: Vec<bool>,
}

impl TypedShape {
    fn add(&mut self, character: char) {
        self.is_blank.push(character.is_whitespace());
    }

    fn erase_character(&mut self) {
        self.is_blank.pop();
    }

    /// Takes off the last word and the blanks behind it. A CLI may erase less,
    /// such as only `main` of `use/main`, but none erases more.
    fn erase_word(&mut self) {
        while self.is_blank.pop_if(|is_blank| *is_blank).is_some() {}
        while self.is_blank.pop_if(|is_blank| !*is_blank).is_some() {}
    }

    fn has_a_word(&self) -> bool {
        self.is_blank.contains(&false)
    }
}

/// What one input did with the input line: nothing was sent, or Enter sent an
/// empty line, a line whose text no key showed, a command of the program such
/// as `/model`, or a line with text. Ordered, so that the most an input sent is
/// the one it reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum SentLine {
    #[default]
    Nothing,
    Empty,
    /// Only keys such as an arrow or Escape came before Enter: a choice in a
    /// menu, or an earlier line.
    Unseen,
    Command,
    WithText,
}

/// An estimate of the text a person typed at a CLI's input line and has not
/// sent or cleared (0012 A5), read from the keys alone. It counts typed
/// characters, takes one off for an erase key, and returns to zero on Enter
/// or a line-clearing key. A key that edits in a way it cannot follow, such
/// as an arrow or a word erase, keeps it above zero, so an error only holds
/// directives longer and never types after a person's text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputDraft {
    characters: usize,
    content: LineContent,
    typed: TypedShape,
    /// The last key was a backslash, so Enter may break the line.
    after_backslash: bool,
    in_paste: bool,
    escape: Escape,
    /// How often a key sent or cleared the line.
    line_ends: u64,
}

impl InputDraft {
    /// True while the person may have text at the input line that was not
    /// sent or cleared. An escape that no sequence followed is a lone Escape
    /// key, whose effect on the line is unknown.
    #[must_use]
    pub fn is_unsent(&self) -> bool {
        self.characters > 0 || self.escape != Escape::None
    }

    /// How often a key sent or cleared the line: a higher count after an input
    /// says that the line is empty of all that stood on it before.
    #[must_use]
    pub fn line_ends(&self) -> u64 {
        self.line_ends
    }

    /// Reads one input that a person's client sent to the terminal, and
    /// tells what it sent.
    #[must_use]
    pub fn feed(&mut self, bytes: &[u8]) -> SentLine {
        let mut sent = SentLine::Nothing;
        for character in String::from_utf8_lossy(bytes).chars() {
            sent = sent.max(self.line_sent_by(character));
            self.read(character);
        }
        self.settle_lone_escape();
        sent
    }

    /// Reads one input that the person typed at a menu or a question on the
    /// screen. Its characters choose there and are no text at the input line,
    /// so what the line holds stays as it was.
    #[must_use]
    pub fn feed_choice(&mut self, bytes: &[u8]) -> SentLine {
        let (content, typed, line_ends) = (self.content, self.typed.clone(), self.line_ends);
        let sent = self.feed(bytes);
        if self.line_ends == line_ends {
            self.content = content;
            self.typed = typed;
        }
        sent.min(SentLine::Unseen)
    }

    /// What `character` sends, read before it changes the line.
    fn line_sent_by(&self, character: char) -> SentLine {
        if self.escape != Escape::None || !self.sends_line(character) {
            SentLine::Nothing
        } else if !self.is_unsent() {
            SentLine::Empty
        } else {
            match self.content {
                LineContent::Unseen => SentLine::Unseen,
                LineContent::CommandName | LineContent::Command => SentLine::Command,
                LineContent::Text => SentLine::WithText,
            }
        }
    }

    /// A terminal sends an Alt chord in one input, so an escape that ends an
    /// input is a lone Escape key: the line stays held until the next Enter.
    fn settle_lone_escape(&mut self) {
        if self.escape == Escape::Started {
            self.escape = Escape::None;
            self.keep_unsent();
        }
    }

    fn read(&mut self, character: char) {
        match std::mem::take(&mut self.escape) {
            Escape::None => self.read_key(character),
            Escape::Started => self.read_after_escape(character),
            Escape::ControlSequence(parameters) => {
                self.read_control_sequence(parameters, character);
            }
            // `ESC O` and one character: a cursor or function key.
            Escape::SingleShift => self.keep_unsent(),
        }
    }

    fn read_key(&mut self, character: char) {
        let breaks_the_line = character == LINE_BREAK || character == ENTER;
        if character == ESCAPE {
            self.escape = Escape::Started;
        } else if self.sends_or_clears(character) {
            self.characters = 0;
            self.content = LineContent::default();
            self.typed = TypedShape::default();
            self.after_backslash = false;
            self.line_ends += 1;
        } else if character == BACKSPACE || character == DELETE {
            self.characters = self.characters.saturating_sub(1);
            self.typed.erase_character();
            self.after_backslash = false;
            self.settle_content();
        } else if character == WORD_ERASE && !self.in_paste {
            self.erase_word();
        } else if character == '\t' || breaks_the_line || !character.is_control() || self.in_paste {
            self.content = self.content.with(character);
            self.typed.add(character);
            self.after_backslash = character == LINE_BREAK_ESCAPE;
            self.characters += 1;
        } else {
            // Another control key: its effect on the line is unknown, so the
            // line stays held.
            self.keep_unsent();
        }
    }

    /// Enter outside a paste sends the line; a line-clearing key empties it.
    fn sends_or_clears(&self, character: char) -> bool {
        self.sends_line(character) || LINE_CLEARING_KEYS.contains(&character)
    }

    fn sends_line(&self, character: char) -> bool {
        character == ENTER && !self.in_paste && !self.after_backslash
    }

    fn read_after_escape(&mut self, character: char) {
        match character {
            '[' => self.escape = Escape::ControlSequence(String::new()),
            'O' => self.escape = Escape::SingleShift,
            BACKSPACE | DELETE => self.erase_word(),
            // A lone escape, or an Alt chord: unknown effect on the line.
            _ => self.keep_unsent(),
        }
    }

    fn read_control_sequence(&mut self, mut parameters: String, character: char) {
        if !('@'..='~').contains(&character) {
            parameters.push(character);
            self.escape = Escape::ControlSequence(parameters);
            return;
        }
        if character == '~' && parameters == PASTE_START {
            self.in_paste = true;
        } else if character == '~' && parameters == PASTE_END {
            self.in_paste = false;
        } else if !NON_EDITING_FINALS.contains(&character) {
            // An arrow, Home, End, or Delete key moves or edits the line in
            // a way this count cannot follow.
            self.keep_unsent();
        }
    }

    /// How much of the line a CLI erases is not sure, so the line stays held.
    fn erase_word(&mut self) {
        self.typed.erase_word();
        self.settle_content();
        self.keep_unsent();
    }

    /// Without a word left, nothing tells what the line holds.
    fn settle_content(&mut self) {
        if !self.typed.has_a_word() {
            self.content = LineContent::default();
        }
    }

    fn keep_unsent(&mut self) {
        self.characters = self.characters.max(1);
        self.after_backslash = false;
    }
}

#[cfg(test)]
#[path = "input_draft.tests.rs"]
mod tests;
