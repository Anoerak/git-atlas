//! The settings that pick one of a few words, and the range of the one that is a number.

use gtk::glib;

// The extension's range for commits per page; the default is the page both other apps read.
pub const PAGE_MIN: u32 = 50;
pub const PAGE_MAX: u32 = 5000;

pub fn clamp_page(value: i64) -> u32 {
    value.clamp(i64::from(PAGE_MIN), i64::from(PAGE_MAX)) as u32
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
