#[derive(PartialEq, Debug, Clone, Copy)]
pub enum LinePosition {
    Single,
    First,
    Middle,
    Last,
}

pub fn convert_to_lines(src: &str) -> impl Iterator<Item = (&str, LinePosition)> {
    let mut lines = src.lines();
    let first = lines.next().unwrap_or("");
    let last = lines.next_back();

    let first_pos = if last.is_some() {
        LinePosition::First
    } else {
        LinePosition::Single
    };

    std::iter::once((first, first_pos))
        .chain(lines.map(|line| (line, LinePosition::Middle)))
        .chain(last.map(|line| (line, LinePosition::Last)))
}

//  //  //  //  //  //  //  //
//        TESTS             //
//  //  //  //  //  //  //  //
#[cfg(test)]
mod basic_validation {
    use super::*;

    #[test]
    fn empty_line() {
        assert!(convert_to_lines("").eq([("", LinePosition::Single)]));
    }
    #[test]
    fn single_line() {
        assert!(convert_to_lines("12345").eq([("12345", LinePosition::Single)]));
    }
    #[test]
    fn two_line() {
        assert!(convert_to_lines("123\n45")
            .eq([("123", LinePosition::First), ("45", LinePosition::Last),]));
    }

    #[test]
    fn three_line() {
        assert!(convert_to_lines("1\n23\n45").eq([
            ("1", LinePosition::First),
            ("23", LinePosition::Middle),
            ("45", LinePosition::Last),
        ]));
    }
}
