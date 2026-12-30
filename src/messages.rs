//! Ordered symbols passed to the game's battle text box. Graphics and text
//! expansion are outside these headless scenarios.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messages(Vec<String>);

impl Messages {
    /// Get each message symbol in display order. This list can contain duplicates.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Check for a complete message.
    pub fn has(&self, label: &str) -> bool {
        self.0.iter().any(|message| message == label)
    }

    /// Check for text within one message.
    pub fn contains(&self, text: &str) -> bool {
        self.0.iter().any(|message| message.contains(text))
    }

    /// Check for a complete message. If the check fails, show all messages.
    #[track_caller]
    pub fn assert_has(&self, text: &str) {
        assert!(self.has(text), "missing message {text:?} in {:#?}", self.0);
    }

    /// Check for part of a message.
    #[track_caller]
    pub fn assert_contains(&self, text: &str) {
        assert!(
            self.contains(text),
            "missing text {text:?} in {:#?}",
            self.0
        );
    }

    /// Make sure that no message contains this text.
    #[track_caller]
    pub fn assert_absent(&self, text: &str) {
        assert!(
            !self.contains(text),
            "unexpected text {text:?} in {:#?}",
            self.0
        );
    }

    /// Check the order of text in separate messages. Other messages can occur between them.
    #[track_caller]
    pub fn assert_order(&self, expected: &[&str]) {
        let mut messages = self.0.iter();
        for &part in expected {
            assert!(
                messages.any(|message| message.contains(part)),
                "expected {expected:?} in order, missing {part:?} in {:#?}",
                self.0
            );
        }
    }

    pub(crate) fn record(&mut self, text: String) {
        self.0.push(text);
    }
}
