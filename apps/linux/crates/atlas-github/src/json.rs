//! Reading a parsed document the way the extension does: a value of the wrong kind reads as absent, and a missing key reads as null.

use serde_json::Value;

static NULL: Value = Value::Null;

pub fn null() -> &'static Value {
    &NULL
}

pub trait Lenient {
    fn text(&self) -> Option<&str>;
    fn int(&self) -> Option<i64>;
    fn flag(&self) -> Option<bool>;
    fn items(&self) -> &[Value];
}

impl Lenient for Value {
    fn text(&self) -> Option<&str> {
        self.as_str()
    }

    fn int(&self) -> Option<i64> {
        self.as_f64().filter(|number| number.is_finite()).map(|number| number as i64)
    }

    fn flag(&self) -> Option<bool> {
        self.as_bool()
    }

    fn items(&self) -> &[Value] {
        self.as_array().map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_wrong_kind_of_value_reads_as_absent() {
        let value = json!({"a": "x", "n": 3, "f": 2.9, "b": true, "list": [1, 2]});
        assert_eq!(value["a"].text(), Some("x"));
        assert_eq!(value["n"].text(), None);
        assert_eq!(value["n"].int(), Some(3));
        assert_eq!(value["f"].int(), Some(2));
        assert_eq!(value["a"].int(), None);
        assert_eq!(value["b"].flag(), Some(true));
        assert_eq!(value["a"].flag(), None);
        assert_eq!(value["list"].items().len(), 2);
        assert!(value["a"].items().is_empty());
        assert!(value["missing"]["deeper"].is_null());
    }
}
