// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use toml::de::DeTable;
use toml::de::DeValue;

use super::*;

/// The depth that the scanner finds.
fn depth(text: &str) -> usize {
    let fits = |limit: &usize| check_depth(text.as_bytes(), *limit).is_ok();
    (0..=text.len()).find(fits).unwrap()
}

/// How many tables and arrays lie in one another in `value`, with itself.
fn depth_of(value: &DeValue<'_>) -> usize {
    match value {
        DeValue::Table(table) => depth_in(table) + 1,
        DeValue::Array(array) => {
            let deepest = array.iter().map(|one| depth_of(one.get_ref())).max();
            deepest.unwrap_or(0) + 1
        }
        DeValue::String(_)
        | DeValue::Integer(_)
        | DeValue::Float(_)
        | DeValue::Boolean(_)
        | DeValue::Datetime(_) => 0,
    }
}

fn depth_in(table: &DeTable<'_>) -> usize {
    let deepest = table.values().map(|one| depth_of(one.get_ref())).max();
    deepest.unwrap_or(0)
}

#[test]
fn counts_every_way_to_nest() {
    for (text, expected) in [
        ("", 0),
        ("a = 1\nb = 1.5", 0),
        ("a.b.c = 1.5", 2),
        ("\"a.b\".'c.d' = 1", 1),
        ("[a . b]\nc.d = 1", 3),
        ("[a.b]\n[c]\nd = 1", 2),
        ("[[a.b]]", 2),
        ("a = [[], [[1.0]]]", 3),
        ("a = { b.c = { d = 1 } }\ne = 1", 3),
        ("a = { b.c = 1, d.e.f = 1 }", 3),
        ("a = [ { b = 1 }, # ]]] {{{\n { c = [ ] } ]", 3),
        ("a = '[[['\nb = \"[[[\\\"[[[\"", 0),
        ("a = '''\n[[['''''\nb = \"\"\"[\\\"\"\"[\"\"\"\"\"", 0),
        ("\u{feff}\"a.b\" = 1", 0),
        ("a = [1]\r\nb = [1]", 1),
    ] {
        assert_eq!(depth(text), expected, "{text}");
    }
}

#[test]
fn names_the_line_that_goes_too_deep() {
    let deepest = "[".repeat(MAX_TOML_DEPTH);
    let text = |brackets: &str| format!("a = '''\n\n'''\nb = {brackets}");
    assert_eq!(check_toml_depth(text(&deepest).as_bytes()), Ok(()));
    let deeper = text(&format!("{deepest}["));
    let too_deep = TomlTooDeep { line: 4 };
    assert_eq!(check_toml_depth(deeper.as_bytes()), Err(too_deep));
}

/// The depth of what the parser builds from `text`, which it may refuse at the same time.
fn built_depth(text: &str) -> usize {
    let (table, _) = DeTable::parse_recoverable(text);
    depth_in(table.get_ref())
}

#[test]
fn counts_what_the_parser_builds_from_an_invalid_text() {
    for (text, levels) in [
        ("a = '' b.c.d = {", 3),
        ("a = 1, b.c.d = {", 3),
        ("a = {} b.c.d = {", 3),
        ("a x = b.c.d = {", 3),
        ("b.c.d , = {", 3),
        ("b.c.d = , {", 3),
        ("a = ] b.c.d = {", 3),
        ("a = '' {[} b.c.d = {", 3),
        ("a = 1 .b.c.d = {", 4),
    ] {
        let nested = format!("a = {{ {}", text.repeat(8));
        let built = built_depth(&nested);
        assert!(built > levels * 8, "{text}: {built}");
        assert!(built <= depth(&nested), "{text}: {built}");
    }
}

proptest! {
    /// What the parser builds lies at most twice as deep as the scanner says, because a header
    /// may name an array and its last table at once. The scanner is exact for valid texts
    /// without such a header.
    #[test]
    fn never_overlooks_what_the_parser_builds(
        parts in prop::collection::vec(prop::sample::select(vec![
            "a", "b", ".", " = ", "[", "]", "[[", "]]", "{", "}", ", ", "\n", "\"", "'", "\"\"\"",
            "'''", "\\", "#", "1", " = 1\n", ".b = {", "a = [", "\n[a.b]\n", "\n[[a.b]]\n",
        ]), 0..24),
    ) {
        let text = parts.concat();
        prop_assert!(built_depth(&text) <= 2 * depth(&text), "{}", text);
        let has_arrays = text.lines().any(|line| line.trim_start().starts_with("[["));
        if !has_arrays && DeTable::parse(&text).is_ok() {
            prop_assert_eq!(built_depth(&text), depth(&text), "{}", text);
        }
    }

    /// A table in brackets goes on after a mistake, and so does the scanner.
    #[test]
    fn never_overlooks_a_key_of_a_table_in_brackets(
        parts in prop::collection::vec(prop::sample::select(vec![
            "a", "b.c.d", ".e.f", " = ", " = {", "}", " = [", "]", "{", "[", ", ", " ", "\n", "''",
            "1", "1.5", "# ", " = ''", " = 1 ", "\n[g.h]\n",
        ]), 0..32),
    ) {
        let text = format!("a = {{{}", parts.concat());
        prop_assert!(built_depth(&text) <= 2 * depth(&text), "{}", text);
    }
}
