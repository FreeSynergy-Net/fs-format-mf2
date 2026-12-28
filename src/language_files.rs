//! [`language_files!`](crate::language_files): the `TEXTS` constant of a crate, one embedded text file per language.
//!
//! Pattern: Factory method (as a declarative macro, because `include_str!` has to run in the caller) – from the (language, path)
//! pairs it makes the list of [`Source`](crate::Source)s, in the order written (English first, by convention). A third language is
//! one more pair, not a new macro.

/// The text files of a crate, embedded, as `&[Source; N]`: one `"language" => "path"` pair per language.
///
/// The paths are read like in `include_str!`: relative to the file that calls the macro.
///
/// ```ignore
/// pub const TEXTS: &[Source] = language_files!("en" => "texts/en.mf2", "de" => "texts/de.mf2");
/// ```
#[macro_export]
macro_rules! language_files {
    ($($language:literal => $path:literal),+ $(,)?) => {
        &[
            $(
                $crate::Source {
                    language: $language,
                    text: ::core::include_str!($path),
                },
            )+
        ]
    };
}
