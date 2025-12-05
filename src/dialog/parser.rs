//! Dialog text parser.

use crate::error::{DialogGenError, Result};

use super::DialogSegment;

/// Parse dialog text into segments.
///
/// Expected format:
/// ```text
/// SpeakerName: Dialog line here.
/// OtherSpeaker: Response here.
/// ```
pub fn parse_dialog(text: &str) -> Result<Vec<DialogSegment>> {
    let mut segments = Vec::new();
    let mut index = 0;

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some((speaker, text)) = line.split_once(':') {
            let speaker = speaker.trim();
            let text = text.trim();

            if speaker.is_empty() || text.is_empty() {
                continue;
            }

            segments.push(DialogSegment {
                index,
                speaker_id: speaker.to_lowercase().replace(' ', "_"),
                text: text.to_string(),
                emotion: None,
            });
            index += 1;
        }
    }

    if segments.is_empty() {
        return Err(DialogGenError::ParseError("No valid dialog segments found".into()).into());
    }

    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_dialog() {
        let text = "Maya: Hello!\nDev: Hi there!";
        let segments = parse_dialog(text).unwrap();
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].speaker_id, "maya");
        assert_eq!(segments[0].text, "Hello!");
        assert_eq!(segments[1].speaker_id, "dev");
        assert_eq!(segments[1].text, "Hi there!");
    }

    #[test]
    fn test_parse_with_empty_lines() {
        let text = "Maya: Line one.\n\nDev: Line two.";
        let segments = parse_dialog(text).unwrap();
        assert_eq!(segments.len(), 2);
    }

    #[test]
    fn test_parse_multiword_speaker() {
        let text = "Dr Smith: Welcome to the show.";
        let segments = parse_dialog(text).unwrap();
        assert_eq!(segments[0].speaker_id, "dr_smith");
    }

    #[test]
    fn test_parse_with_colons_in_text() {
        let text = "Maya: Here's the time: 3:00 PM.";
        let segments = parse_dialog(text).unwrap();
        assert_eq!(segments[0].text, "Here's the time: 3:00 PM.");
    }

    #[test]
    fn test_parse_empty_returns_error() {
        let text = "";
        let result = parse_dialog(text);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_indexes_sequential() {
        let text = "A: One.\nB: Two.\nA: Three.";
        let segments = parse_dialog(text).unwrap();
        assert_eq!(segments[0].index, 0);
        assert_eq!(segments[1].index, 1);
        assert_eq!(segments[2].index, 2);
    }
}
