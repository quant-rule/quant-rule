//! Run notes and tags.
//!
//! An annotation is profile-owned evidence about a run. It is append-only and
//! never changes the shared run row or the canonical digest. The latest version
//! is the current note and tags; the list is the history.

use serde::{Deserialize, Serialize};

use crate::run::RunId;

/// The maximum note length in characters.
pub const ANNOTATION_NOTE_MAX: usize = 4_000;
/// The maximum number of tags in one version.
pub const ANNOTATION_TAGS_MAX: usize = 32;
/// The maximum tag length in characters.
pub const ANNOTATION_TAG_MAX: usize = 64;

/// One append-only run annotation version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunAnnotation {
    /// The run the annotation names.
    pub run_id: RunId,
    /// The per-profile version, starting at 1.
    pub version: u64,
    /// The authoring profile.
    pub owner: String,
    /// The trimmed note, possibly empty when tags are present.
    pub note: String,
    /// The normalized unique tags, sorted.
    pub tags: Vec<String>,
    /// The server UTC creation time, RFC 3339.
    pub created_at: String,
}

/// One run's annotation history, newest version first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunAnnotations {
    /// The run the history names.
    pub run_id: RunId,
    /// Every version, newest first.
    pub versions: Vec<RunAnnotation>,
}

/// One request to append a run annotation.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnnotateRunRequest {
    /// The note text; trimmed by the server.
    #[serde(default)]
    pub note: String,
    /// The tags; trimmed, deduplicated, and sorted by the server.
    #[serde(default)]
    pub tags: Vec<String>,
}

impl AnnotateRunRequest {
    /// Validate and normalize one request.
    ///
    /// # Errors
    ///
    /// Returns a message when the note or a tag is too long, a tag is empty,
    /// there are too many tags, or both fields are empty.
    pub fn normalize(self) -> Result<Self, String> {
        let note = self.note.trim().to_owned();
        if note.chars().count() > ANNOTATION_NOTE_MAX {
            return Err(format!(
                "the note is longer than {ANNOTATION_NOTE_MAX} characters"
            ));
        }
        let mut tags = Vec::new();
        for tag in self.tags {
            let tag = tag.trim().to_owned();
            if tag.is_empty() {
                return Err(String::from("a tag must not be empty"));
            }
            if tag.chars().count() > ANNOTATION_TAG_MAX {
                return Err(format!(
                    "the tag {tag:?} is longer than {ANNOTATION_TAG_MAX} characters"
                ));
            }
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        tags.sort();
        if tags.len() > ANNOTATION_TAGS_MAX {
            return Err(format!(
                "an annotation carries at most {ANNOTATION_TAGS_MAX} tags"
            ));
        }
        if note.is_empty() && tags.is_empty() {
            return Err(String::from(
                "an annotation needs a note or at least one tag",
            ));
        }
        Ok(Self { note, tags })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_or_tag_is_required() {
        assert!(AnnotateRunRequest::default().normalize().is_err());
        assert!(
            AnnotateRunRequest {
                note: "  ".to_owned(),
                tags: vec!["  ".to_owned()],
            }
            .normalize()
            .is_err()
        );
    }

    #[test]
    fn tags_are_trimmed_deduplicated_and_sorted() {
        let request = AnnotateRunRequest {
            note: "  a note  ".to_owned(),
            tags: vec![" b ".to_owned(), "a".to_owned(), "b".to_owned()],
        }
        .normalize()
        .expect("valid");
        assert_eq!(request.note, "a note");
        assert_eq!(request.tags, vec!["a", "b"]);
    }

    #[test]
    fn an_overlong_note_or_tag_is_refused() {
        assert!(
            AnnotateRunRequest {
                note: "x".repeat(ANNOTATION_NOTE_MAX + 1),
                tags: Vec::new(),
            }
            .normalize()
            .is_err()
        );
        assert!(
            AnnotateRunRequest {
                note: String::new(),
                tags: vec!["x".repeat(ANNOTATION_TAG_MAX + 1)],
            }
            .normalize()
            .is_err()
        );
    }

    #[test]
    fn too_many_tags_are_refused() {
        let tags = (0..=ANNOTATION_TAGS_MAX)
            .map(|index| format!("t{index}"))
            .collect();
        assert!(
            AnnotateRunRequest {
                note: String::new(),
                tags,
            }
            .normalize()
            .is_err()
        );
    }
}
