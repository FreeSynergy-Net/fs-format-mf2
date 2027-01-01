//! One single `MessageFormat` 2 message as `Words`: what one entry of a language map of a text object holds (feature `compile`).
//!
//! Pattern: Adapter – `Mf2Texts` of one language with one message; the maker that a text object reader asks (`Mf2Patterns`) belongs in
//! `fs-object-text` (its ICU implementation, behind a feature) once the split is done: that crate then depends on this reader, so no type of it is named here.

use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

use fs_object_language_tag::Language as Tag;
use fs_object_text::words::{TEXT_MAX_BYTES, TextId};

use crate::Mf2Texts;
use crate::backend::Compiled;
use crate::date_data::registry_for;
use crate::texts;

/// The longest message taken, in bytes: the bound of one stored text, [`TEXT_MAX_BYTES`] (one bound, the other derived, so a message that
/// passes here also fits a text object). Imported texts are untrusted, so a longer one is refused BEFORE it reaches the compiler of `mf2`.
pub const MESSAGE_MAX_BYTES: usize = TEXT_MAX_BYTES;

/// Why a message was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRefused {
    /// The text is empty or only blanks.
    Blank,
    /// The text is longer than [`MESSAGE_MAX_BYTES`].
    TooLong,
    /// The text is no `MessageFormat` 2 message.
    NotMf2,
}

impl MessageRefused {
    /// The stable code of the refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Blank => "message-blank",
            Self::TooLong => "message-too-long",
            Self::NotMf2 => "message-not-mf2",
        }
    }
}

impl fmt::Display for MessageRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Blank => "the message is blank",
            Self::TooLong => "the message is too long",
            Self::NotMf2 => "not a MessageFormat 2 message",
        })
    }
}

impl std::error::Error for MessageRefused {}

impl Mf2Texts {
    /// The texts of ONE message `written` in `language`, known as `id`. Dates are neutral, as with all sources.
    ///
    /// # Errors
    /// [`MessageRefused`] for a blank text, one longer than [`MESSAGE_MAX_BYTES`], or one that is no `MessageFormat` 2 message.
    pub fn message(language: &Tag, id: &TextId, written: &str) -> Result<Self, MessageRefused> {
        let tag = language.as_str().to_owned();
        if written.trim().is_empty() {
            return Err(MessageRefused::Blank);
        }
        if written.len() > MESSAGE_MAX_BYTES {
            return Err(MessageRefused::TooLong);
        }
        let compiled = mf2::compile_str(written, &tag).map_err(|_| MessageRefused::NotMf2)?;
        let key = id.as_str().to_owned();
        Ok(Self {
            chain: vec![texts::Language {
                tag: tag.clone(),
                messages: Box::new(Compiled {
                    tag,
                    messages: HashMap::from([(key.clone(), written.to_owned())]),
                    cache: Mutex::new(HashMap::from([(key, Some(compiled))])),
                }),
                registry: registry_for(false),
            }],
        })
    }
}
