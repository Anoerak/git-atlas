//! Replaces only what differs between the rows a list shows and the rows it should show, so that a list that is scrolled keeps its
//! place and the widgets of the rows that did not change.

use std::ops::Range;

use gtk::{gio, glib};

/// How many rows the two lists share at the start, how many rows to take out after them, and the range of the new rows to put in.
/// Rows past the changed middle are left alone.
pub fn changed_range<T: PartialEq>(old: &[T], new: &[T]) -> (usize, usize, Range<usize>) {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    (start, old.len() - start - end, start..new.len() - end)
}

/// Makes `store` hold `items`, and `shown` too. False when they were the same.
pub fn splice_store<T: Clone + PartialEq + 'static>(store: &gio::ListStore, shown: &mut Vec<T>, items: Vec<T>) -> bool {
    let (start, removed, added) = changed_range(shown, &items);
    if removed == 0 && added.is_empty() {
        return false;
    }
    let objects: Vec<glib::BoxedAnyObject> =
        items[added].iter().map(|item| glib::BoxedAnyObject::new(item.clone())).collect();
    store.splice(start as u32, removed as u32, &objects);
    *shown = items;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_middle_of_a_changed_list_is_replaced() {
        assert_eq!(changed_range(&[1, 2, 3], &[1, 2, 3]), (3, 0, 3..3));
        assert_eq!(changed_range(&[2, 3], &[1, 2, 3]), (0, 0, 0..1));
        assert_eq!(changed_range(&[1, 2, 3], &[1, 9, 3]), (1, 1, 1..2));
        assert_eq!(changed_range(&[1, 2, 3, 4], &[1, 4]), (1, 2, 1..1));
        assert_eq!(changed_range(&[], &[1, 2]), (0, 0, 0..2));
        assert_eq!(changed_range(&[1, 2], &[]), (0, 2, 0..0));
        // Rows that repeat must not be counted twice from both ends.
        assert_eq!(changed_range(&[7, 7], &[7, 7, 7]), (2, 0, 2..3));
        assert_eq!(changed_range(&[7, 7, 7], &[7, 7]), (2, 1, 2..2));
    }
}
