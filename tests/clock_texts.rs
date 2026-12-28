//! The clock's texts as text objects: one id holds all translations, and a window that follows the person's language shows them in the new
//! language after ONE change, while the instant it shows stays the same (row 6, case 3 "language and clock").
//!
//! Pattern: Conformance rows - the clock's two texts (`clock.title`, `clock.date`) as `.mf2` sources of two languages, a window that follows
//! the language object (`LanguageWindow` + `Follower`), one change from the owner.

use std::sync::Arc;

use fs_object_text::words::{
    Args, Follower, LanguageChoice, LanguageOwner, LanguageWindow, TextId, Words,
};
use fs_format_mf2::{Mf2Texts, Source};
use fs_core_registry::live::{Applied, Owner, Revision};
use fs_object_language_tag::Language;

/// The texts of the clock window: the label and the line that shows the instant (the instant is an argument, never part of the text).
const SOURCES: &[Source] = &[
    Source {
        language: "en",
        text: "clock.title = Clock\nclock.date = It is {$time} on {$day}\n",
    },
    Source {
        language: "de",
        text: "clock.title = Uhr\nclock.date = Es ist {$time} Uhr am {$day}\n",
    },
];

fn me() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str) -> LanguageChoice {
    LanguageChoice::new(Language::parse(tag).unwrap(), "auto")
}

fn follower() -> Follower<Mf2Texts> {
    Follower::new(|language: &Language| Mf2Texts::new(SOURCES, language))
}

fn say(texts: &Mf2Texts, id: &str) -> String {
    let now = Args::new().text("time", "12:30").text("day", "27.12.");
    texts.say(&TextId::new(id), &now).text().to_owned()
}

/// CL-1: both texts exist in both languages (a text id holds all its translations), and the instant is the same argument in both.
#[test]
fn cl1_one_text_id_holds_both_languages() {
    let en = Mf2Texts::new(SOURCES, &Language::parse("en").unwrap());
    let de = Mf2Texts::new(SOURCES, &Language::parse("de").unwrap());
    assert_eq!(say(&en, "clock.title"), "Clock");
    assert_eq!(say(&de, "clock.title"), "Uhr");
    assert_eq!(say(&en, "clock.date"), "It is 12:30 on 27.12.");
    assert_eq!(say(&de, "clock.date"), "Es ist 12:30 Uhr am 27.12.");
}

/// CL-2: the window follows the language object: one change from the owner, and the label and the date line are in the new language; the
/// time and the day (the instant) are the same in both.
#[test]
fn cl2_a_language_change_changes_the_clock_texts_and_not_the_instant() {
    let mut owner = LanguageOwner::new(choice("en"), Revision(1));
    let window = LanguageWindow::new(me(), None);
    assert_eq!(window.apply(&me(), owner.snapshot(), 0), Applied::Accepted);
    let follow = follower();
    let before = follow.current(&window, 1);
    assert_eq!(say(&before, "clock.title"), "Clock");
    let update = owner
        .change(choice("de"), Revision(2))
        .unwrap()
        .expect("a new choice");
    assert_eq!(window.apply(&me(), update, 2), Applied::Accepted);
    let after = follow.current(&window, 3);
    assert_eq!(say(&after, "clock.title"), "Uhr");
    assert_eq!(say(&after, "clock.date"), "Es ist 12:30 Uhr am 27.12.");
}

/// CL-3: the texts are made once per revision (a second read of the same revision gives the same value), and a window that heard nothing shows
/// English with the refusal named, not a language it never had.
#[test]
fn cl3_the_texts_are_made_once_per_revision_and_a_silent_window_shows_english() {
    let owner = LanguageOwner::new(choice("de"), Revision(1));
    let window = LanguageWindow::new(me(), None);
    let follow = follower();
    let silent = follow.current(&window, 0);
    assert_eq!(
        say(&silent, "clock.title"),
        "Clock",
        "no choice heard: English"
    );
    assert!(window.shown(0).refusal.is_some());
    assert_eq!(window.apply(&me(), owner.snapshot(), 1), Applied::Accepted);
    let (a, b) = (follow.current(&window, 2), follow.current(&window, 3));
    assert!(Arc::ptr_eq(&a, &b), "one value for one revision");
    assert_eq!(say(&a, "clock.title"), "Uhr");
}
