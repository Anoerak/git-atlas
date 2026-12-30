//! Moving a row by dragging it: where a drop lands, and the controllers that carry the row's hash from the drag to the list.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

/// The row a drop at height `y` puts the dragged row above: the first row whose middle is below `y`, or none for the bottom. `rows` are
/// the hash, the top and the height of each row in the list, from the top.
pub(super) fn place_before(rows: &[(String, f64, f64)], y: f64) -> Option<&str> {
    rows.iter().find(|(_, top, height)| top + height / 2.0 > y).map(|(hash, _, _)| hash.as_str())
}

/// The hash of the row travels as text.
pub(super) fn drag_source(row: &gtk::ListBoxRow, hash: &str) {
    let source = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build();
    let carried = hash.to_string();
    source.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&carried.to_value())));
    let weak = row.downgrade();
    source.connect_drag_begin(move |source, _| {
        if let Some(row) = weak.upgrade() {
            source.set_icon(Some(&gtk::WidgetPaintable::new(Some(&row))), 0, 0);
        }
    });
    row.add_controller(source);
}

/// The row a drop at `y` lands above, read from where the rows are now.
fn target_at(list: &gtk::ListBox, rows: &[(String, gtk::ListBoxRow)], y: f64) -> Option<String> {
    let places: Vec<(String, f64, f64)> = rows
        .iter()
        .filter_map(|(hash, row)| {
            row.compute_bounds(list).map(|b| (hash.clone(), f64::from(b.y()), f64::from(b.height())))
        })
        .collect();
    place_before(&places, y).map(str::to_string)
}

const BEFORE: &str = "rebase-drop-before";
const AFTER: &str = "rebase-drop-after";

fn clear_marks(rows: &[(String, gtk::ListBoxRow)]) {
    for (_, row) in rows {
        row.remove_css_class(BEFORE);
        row.remove_css_class(AFTER);
    }
}

fn mark(rows: &[(String, gtk::ListBoxRow)], before: Option<&str>) {
    clear_marks(rows);
    match before {
        Some(hash) => rows.iter().filter(|(row, _)| row == hash).for_each(|(_, row)| row.add_css_class(BEFORE)),
        None => rows.last().iter().for_each(|(_, row)| row.add_css_class(AFTER)),
    }
}

/// Makes the list take drops: a line shows where the row would land, and `moved` gets the dragged hash and the row it goes above.
/// `rows` says which rows the list holds now, in order.
pub(super) fn drop_target(
    list: &gtk::ListBox,
    rows: Rc<dyn Fn() -> Vec<(String, gtk::ListBoxRow)>>,
    moved: Rc<dyn Fn(String, Option<String>)>,
) {
    let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
    let (shown, listed) = (list.downgrade(), rows.clone());
    target.connect_motion(move |_, _, y| {
        if let Some(list) = shown.upgrade() {
            let rows = listed();
            let before = target_at(&list, &rows, y);
            mark(&rows, before.as_deref());
        }
        gdk::DragAction::MOVE
    });
    let listed = rows.clone();
    target.connect_leave(move |_| clear_marks(&listed()));
    let (shown, listed) = (list.downgrade(), rows);
    target.connect_drop(move |_, value, _, y| {
        let Some(list) = shown.upgrade() else { return false };
        let Ok(dragged) = value.get::<String>() else { return false };
        let rows = listed();
        let before = target_at(&list, &rows, y);
        clear_marks(&rows);
        // The list is changed after the drag has ended, not while its source row is still being dragged.
        let moved = moved.clone();
        glib::idle_add_local_once(move || moved(dragged, before));
        true
    });
    list.add_controller(target);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<(String, f64, f64)> {
        vec![("a".into(), 0.0, 40.0), ("b".into(), 40.0, 40.0), ("c".into(), 80.0, 40.0)]
    }

    #[test]
    fn a_drop_in_the_upper_half_of_a_row_lands_above_it() {
        assert_eq!(place_before(&rows(), 5.0), Some("a"));
        assert_eq!(place_before(&rows(), 45.0), Some("b"));
        assert_eq!(place_before(&rows(), 19.9), Some("a"));
    }

    #[test]
    fn a_drop_in_the_lower_half_lands_above_the_next_row() {
        assert_eq!(place_before(&rows(), 20.1), Some("b"));
        assert_eq!(place_before(&rows(), 75.0), Some("c"));
    }

    #[test]
    fn a_drop_below_the_middle_of_the_last_row_goes_to_the_bottom() {
        assert_eq!(place_before(&rows(), 101.0), None);
        assert_eq!(place_before(&rows(), 500.0), None);
        assert_eq!(place_before(&[], 10.0), None);
    }
}
