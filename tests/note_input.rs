//! Check create/edit content conversion with local fixtures and no Evernote access.

use reeknote::editor::wrap_enml;
use reeknote::models::Note;
use reeknote::reeknote::NotesService;
use std::io::Write;

/// Both note workflows must preserve line breaks from literal content and files.
#[test]
fn create_and_edit_preserve_line_breaks_from_text_and_files() {
    let content = "my first line\nmy second line";
    let expected = wrap_enml("<p>my first line<br/>my second line</p>\n");
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(content.as_bytes()).unwrap();
    let existing = Note {
        title: "Existing note".to_string(),
        content: wrap_enml("<p>Old content</p>"),
        ..Note::default()
    };

    for note in [None, Some(&existing)] {
        for input in [
            content.to_string(),
            file.path().to_str().unwrap().to_string(),
        ] {
            let parsed = NotesService::parse_input(
                note.is_none().then(|| "New note".to_string()),
                Some(input),
                Vec::new(),
                None,
                None,
                Vec::new(),
                note,
                None,
                None,
                false,
            )
            .unwrap();
            assert_eq!(parsed.content.as_deref(), Some(expected.as_str()));
            assert_eq!(
                parsed.title.as_deref(),
                Some(if note.is_some() {
                    "Existing note"
                } else {
                    "New note"
                }),
            );
        }
    }
}
