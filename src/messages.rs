//! Ordered symbols passed to the game's battle text box. Graphics and text
//! expansion are outside these headless scenarios.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messages {
    labels: Vec<String>,
    moves: Vec<(crate::Side, crate::Move)>,
}

impl Messages {
    /// Get each message symbol in display order. This list can contain duplicates.
    pub fn as_slice(&self) -> &[String] {
        &self.labels
    }

    /// The side and move at each UsedMoveText callback. An interrupted
    /// action need not reach the callback, and a called move can reach it again.
    pub fn moves(&self) -> &[(crate::Side, crate::Move)] {
        &self.moves
    }

    pub(crate) fn announce(&mut self, entry: (crate::Side, crate::Move)) {
        self.moves.push(entry);
    }

    /// Check for a complete message.
    pub fn has(&self, label: &str) -> bool {
        self.labels.iter().any(|message| message == label)
    }

    /// Check for text within one message.
    pub fn contains(&self, text: &str) -> bool {
        self.labels.iter().any(|message| message.contains(text))
    }

    /// Check for a complete message. If the check fails, show all messages.
    #[track_caller]
    pub fn assert_has(&self, text: &str) {
        assert!(
            self.has(text),
            "missing message {text:?} in {:#?}",
            self.labels
        );
    }

    /// Check for part of a message.
    #[track_caller]
    pub fn assert_contains(&self, text: &str) {
        assert!(
            self.contains(text),
            "missing text {text:?} in {:#?}",
            self.labels
        );
    }

    /// Make sure that no message contains this text.
    #[track_caller]
    pub fn assert_absent(&self, text: &str) {
        assert!(
            !self.contains(text),
            "unexpected text {text:?} in {:#?}",
            self.labels
        );
    }

    /// Check the order of text in separate messages. Other messages can occur between them.
    #[track_caller]
    pub fn assert_order(&self, expected: &[&str]) {
        let mut messages = self.labels.iter();
        for &part in expected {
            assert!(
                messages.any(|message| message.contains(part)),
                "expected {expected:?} in order, missing {part:?} in {:#?}",
                self.labels
            );
        }
    }

    pub(crate) fn record(&mut self, text: String) {
        self.labels.push(text);
    }
}
