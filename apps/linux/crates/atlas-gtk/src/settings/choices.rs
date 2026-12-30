//! The settings that pick one of a few words, and the range of the one that is a number.

use gtk::glib;

// The extension's range for commits per page; the default is the page both other apps read.
pub const PAGE_MIN: u32 = 50;
pub const PAGE_MAX: u32 = 5000;

/// How long the pointer rests on a commit or a branch before its card rises, in milliseconds: the macOS range, half a second to start.
pub const HOVER_DELAY_MIN: u32 = 100;
pub const HOVER_DELAY_MAX: u32 = 2000;
pub const HOVER_DELAY_DEFAULT: u32 = 500;

pub fn clamp_hover_delay(value: i64) -> u32 {
    value.clamp(i64::from(HOVER_DELAY_MIN), i64::from(HOVER_DELAY_MAX)) as u32
}

/// How many plain commits in a row the graph folds into one line: the macOS menu offers 2 to 9.
pub const RUN_MIN: u32 = 2;
pub const RUN_MAX: u32 = 9;

pub fn clamp_run_length(value: i64) -> u32 {
    value.clamp(i64::from(RUN_MIN), i64::from(RUN_MAX)) as u32
}

pub fn clamp_page(value: i64) -> u32 {
    value.clamp(i64::from(PAGE_MIN), i64::from(PAGE_MAX)) as u32
}

/// How often the pull request page asks GitHub again, in seconds: the choices the macOS app offers, five minutes to start with.
pub const PULLS_REFRESH: [u32; 5] = [60, 120, 300, 600, 1800];
pub const PULLS_REFRESH_DEFAULT: u32 = 300;

/// A value that is not one of the choices is no choice: the default stands.
pub fn clamp_pulls_refresh(value: i64) -> u32 {
    PULLS_REFRESH.into_iter().find(|seconds| i64::from(*seconds) == value).unwrap_or(PULLS_REFRESH_DEFAULT)
}

/// How often the inbox is asked for again, in seconds, never faster than GitHub's own wait: a minute to start with.
pub const INBOX_REFRESH: [u32; 4] = [60, 120, 300, 600];
pub const INBOX_REFRESH_DEFAULT: u32 = 60;

pub fn clamp_inbox_refresh(value: i64) -> u32 {
    INBOX_REFRESH.into_iter().find(|seconds| i64::from(*seconds) == value).unwrap_or(INBOX_REFRESH_DEFAULT)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "AtlasFileView")]
pub enum FileView {
    List,
    #[default]
    Tree,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "AtlasDiffLayout")]
pub enum DiffLayout {
    #[default]
    Inline,
    Split,
}

impl FileView {
    pub fn key(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Tree => "tree",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "list" => Some(Self::List),
            "tree" => Some(Self::Tree),
            _ => None,
        }
    }
}

impl DiffLayout {
    pub fn key(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Split => "split",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "inline" => Some(Self::Inline),
            "split" => Some(Self::Split),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_kept_within_the_extensions_range() {
        assert_eq!(clamp_page(0), 50);
        assert_eq!(clamp_page(-7), 50);
        assert_eq!(clamp_page(123), 123);
        assert_eq!(clamp_page(5000), 5000);
        assert_eq!(clamp_page(99_999), 5000);
    }

    #[test]
    fn the_inbox_refresh_is_one_of_the_choices_or_a_minute() {
        for seconds in INBOX_REFRESH {
            assert_eq!(clamp_inbox_refresh(i64::from(seconds)), seconds);
        }
        for odd in [0, 59, 1800, -60, 1_000_000] {
            assert_eq!(clamp_inbox_refresh(odd), 60, "{odd}");
        }
    }

    #[test]
    fn the_refresh_is_one_of_the_choices_or_the_default() {
        for seconds in PULLS_REFRESH {
            assert_eq!(clamp_pulls_refresh(i64::from(seconds)), seconds);
        }
        for odd in [0, 59, 301, -300, 1_000_000] {
            assert_eq!(clamp_pulls_refresh(odd), 300, "{odd}");
        }
    }

    #[test]
    fn a_choice_is_stored_as_its_word_and_an_unknown_word_is_no_choice() {
        for view in [FileView::List, FileView::Tree] {
            assert_eq!(FileView::from_key(view.key()), Some(view));
        }
        for layout in [DiffLayout::Inline, DiffLayout::Split] {
            assert_eq!(DiffLayout::from_key(layout.key()), Some(layout));
        }
        assert_eq!(FileView::from_key("Tree"), None);
        assert_eq!(DiffLayout::from_key(""), None);
    }
}
