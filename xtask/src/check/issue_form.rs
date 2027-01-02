// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Issue forms against GitHub's form schema.

use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::yaml;
use crate::yaml::Entry;
use crate::yaml::Node;
use crate::yaml::Value;

/// A type of element with the attributes it needs and those it may have.
struct ElementType {
    name: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
}

const MARKDOWN: &str = "markdown";

const ELEMENT_TYPES: [ElementType; 5] = [
    ElementType {
        name: MARKDOWN,
        required: &["value"],
        optional: &[],
    },
    ElementType {
        name: "textarea",
        required: &["label"],
        optional: &["description", "placeholder", "value", "render"],
    },
    ElementType {
        name: "input",
        required: &["label"],
        optional: &["description", "placeholder", "value"],
    },
    ElementType {
        name: "dropdown",
        required: &["label", "options"],
        optional: &["description", "multiple", "default"],
    },
    ElementType {
        name: "checkboxes",
        required: &["label", "options"],
        optional: &["description"],
    },
];

/// Checks the issue form `text` at `file`.
pub(crate) fn check(file: &str, text: &str) -> Vec<Finding> {
    let mut form = Form::new(file);
    match yaml::parse(text) {
        Ok(document) => form.check(&document),
        Err(error) => form.report(error.line, error.to_string()),
    }
    form.findings
}

/// Checks `text`, the settings of the issue forms at `file`.
pub(crate) fn check_config(file: &str, text: &str) -> Vec<Finding> {
    let mut form = Form::new(file);
    match yaml::parse(text) {
        Ok(document) => form.check_config(&document),
        Err(error) => form.report(error.line, error.to_string()),
    }
    form.findings
}

/// The file being checked with what was found in it.
struct Form<'file> {
    file: &'file str,
    findings: Vec<Finding>,
}

impl<'file> Form<'file> {
    fn new(file: &'file str) -> Self {
        Self {
            file,
            findings: Vec::new(),
        }
    }

    fn report(&mut self, line: usize, message: String) {
        self.findings.push(Finding {
            file: self.file.to_owned(),
            line,
            message,
        });
    }

    fn check(&mut self, document: &Node) {
        let required = ["name", "description", "body"];
        let optional = ["assignees", "labels", "title", "type", "projects"];
        let entries = self.keys(document, &required, &optional);
        for key in ["name", "description", "title", "type"] {
            self.text(entries, key);
        }
        for key in ["assignees", "labels", "projects"] {
            if let Some(names) = value(entries, key) {
                self.distinct_texts(names);
            }
        }
        if let Some(body) = value(entries, "body") {
            self.check_body(body);
        }
    }

    fn check_body(&mut self, body: &Node) {
        let mut ids = BTreeSet::new();
        let mut labels = BTreeSet::new();
        let mut has_field = false;
        for element in self.items(body) {
            let entries = self.keys(element, &["type", "attributes"], &["id", "validations"]);
            let Some((line, name)) = self.text(entries, "type") else {
                continue;
            };
            has_field |= name != MARKDOWN;
            let Some(element_type) = ELEMENT_TYPES.iter().find(|known| known.name == name) else {
                self.report(line, format!("the element type `{name}` does not exist"));
                continue;
            };
            if let Some((line, id)) = self.text(entries, "id") {
                self.check_id(line, id);
                self.once(&mut ids, id, line);
            }
            if let Some(attributes) = value(entries, "attributes") {
                let label = self.check_attributes(attributes, element_type);
                if let Some((line, label)) = label {
                    self.once(&mut labels, label, line);
                }
            }
            if let Some(validations) = value(entries, "validations") {
                let entries = self.keys(validations, &[], &["required"]);
                self.switch(entries, "required");
            }
        }
        if !has_field {
            self.report(body.line, "the form has no field to fill in".to_owned());
        }
    }

    /// Checks the attributes of an element and returns its label with the label's line.
    fn check_attributes<'node>(
        &mut self,
        attributes: &'node Node,
        element_type: &ElementType,
    ) -> Option<(usize, &'node str)> {
        let entries = self.keys(attributes, element_type.required, element_type.optional);
        for key in ["value", "description", "placeholder", "render"] {
            self.text(entries, key);
        }
        self.switch(entries, "multiple");
        if let Some(options) = value(entries, "options")
            && element_type.required.contains(&"options")
        {
            if element_type.name == "checkboxes" {
                self.check_checkboxes(options);
            } else {
                self.distinct_texts(options);
            }
        }
        self.text(entries, "label")
    }

    fn check_checkboxes(&mut self, options: &Node) {
        let mut seen = BTreeSet::new();
        for option in self.items(options) {
            let entries = self.keys(option, &["label"], &["required"]);
            self.switch(entries, "required");
            if let Some((line, label)) = self.text(entries, "label") {
                self.once(&mut seen, label, line);
            }
        }
    }

    fn check_config(&mut self, document: &Node) {
        let entries = self.keys(document, &[], &["blank_issues_enabled", "contact_links"]);
        self.switch(entries, "blank_issues_enabled");
        let Some(links) = value(entries, "contact_links") else {
            return;
        };
        for link in self.items(links) {
            let entries = self.keys(link, &["name", "url", "about"], &[]);
            self.text(entries, "name");
            self.text(entries, "about");
            if let Some((line, url)) = self.text(entries, "url")
                && !url.starts_with("https://")
            {
                self.report(
                    line,
                    "the address does not start with `https://`".to_owned(),
                );
            }
        }
    }

    fn check_id(&mut self, line: usize, id: &str) {
        let is_allowed = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        if !id.chars().all(is_allowed) {
            let message = "an ID holds only letters, digits, `-` and `_`";
            self.report(line, message.to_owned());
        }
    }

    /// The entries of the map `node`, whose keys must be `required` or `optional`.
    fn keys<'node>(
        &mut self,
        node: &'node Node,
        required: &[&str],
        optional: &[&str],
    ) -> &'node [Entry] {
        let Value::Map(entries) = &node.value else {
            self.report(node.line, "a map of keys is expected here".to_owned());
            return &[];
        };
        for entry in entries {
            let key = entry.key.as_str();
            if !required.contains(&key) && !optional.contains(&key) {
                self.report(entry.line, format!("the key `{key}` does not exist here"));
            }
        }
        for key in required {
            if value(entries, key).is_none() {
                self.report(node.line, format!("the key `{key}` is missing"));
            }
        }
        entries
    }

    fn items<'node>(&mut self, node: &'node Node) -> &'node [Node] {
        if let Value::List(items) = &node.value {
            return items;
        }
        self.report(node.line, "a list is expected here".to_owned());
        &[]
    }

    fn distinct_texts(&mut self, list: &Node) {
        let mut seen = BTreeSet::new();
        for item in self.items(list) {
            if let Some(text) = self.as_text(item) {
                self.once(&mut seen, text, item.line);
            }
        }
    }

    /// The text at `key` with its line, or `None` if the key is absent.
    fn text<'node>(&mut self, entries: &'node [Entry], key: &str) -> Option<(usize, &'node str)> {
        let node = value(entries, key)?;
        self.as_text(node).map(|text| (node.line, text))
    }

    fn as_text<'node>(&mut self, node: &'node Node) -> Option<&'node str> {
        if let Value::Text(text) = &node.value {
            return Some(text);
        }
        self.report(node.line, "a text is expected here".to_owned());
        None
    }

    fn switch(&mut self, entries: &[Entry], key: &str) {
        if let Some((line, text)) = self.text(entries, key)
            && !["true", "false"].contains(&text)
        {
            let message = "the value is neither `true` nor `false`";
            self.report(line, message.to_owned());
        }
    }

    /// Reports `name` if `seen` holds it already.
    fn once<'node>(&mut self, seen: &mut BTreeSet<&'node str>, name: &'node str, line: usize) {
        if !seen.insert(name) {
            self.report(line, format!("`{name}` stands twice in this form"));
        }
    }
}

fn value<'node>(entries: &'node [Entry], key: &str) -> Option<&'node Node> {
    let entry = entries.iter().find(|entry| entry.key == key)?;
    Some(&entry.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "name: Bug\ndescription: Report it.\nlabels:\n  - bug\nbody:\n";

    fn messages(findings: Vec<Finding>) -> Vec<String> {
        findings
            .into_iter()
            .map(|finding| format!("{}: {}", finding.line, finding.message))
            .collect()
    }

    fn body(elements: &str) -> Vec<String> {
        messages(check("form.yml", &format!("{HEAD}{elements}")))
    }

    const INPUT: &str = "  - type: input\n    id: a\n    attributes:\n      label: A\n";

    #[test]
    fn accepts_every_kind_of_element() {
        let elements = format!(
            "{INPUT}    validations:\n      required: true\n\
             \x20 - type: markdown\n    attributes:\n      value: Text\n\
             \x20 - type: textarea\n    attributes:\n      label: B\n      render: text\n\
             \x20 - type: dropdown\n    attributes:\n      label: C\n      multiple: true\n\
             \x20     options:\n        - One\n        - Two\n\
             \x20 - type: checkboxes\n    attributes:\n      label: D\n      options:\n\
             \x20       - label: Yes, I did\n          required: true\n"
        );
        assert_eq!(body(&elements), Vec::<String>::new());
    }

    #[test]
    fn refuses_unknown_and_missing_keys() {
        assert_eq!(
            messages(check("form.yml", &format!("title2: x\nbody:\n{INPUT}"))),
            [
                "1: the key `title2` does not exist here",
                "1: the key `name` is missing",
                "1: the key `description` is missing",
            ]
        );
        assert_eq!(
            body("  - type: input\n    attributes:\n      value: A\n      options: B\n"),
            [
                "9: the key `options` does not exist here",
                "8: the key `label` is missing",
            ]
        );
    }

    #[test]
    fn refuses_an_unknown_type() {
        assert_eq!(
            body("  - type: slider\n    attributes:\n      label: A\n"),
            ["6: the element type `slider` does not exist"]
        );
    }

    #[test]
    fn refuses_repeated_ids_labels_and_options() {
        let same_id = INPUT.replace("label: A", "label: B");
        assert_eq!(
            body(&format!("{INPUT}{same_id}")),
            ["11: `a` stands twice in this form"]
        );
        let same_label = INPUT.replace("id: a", "id: b");
        assert_eq!(
            body(&format!("{INPUT}{same_label}")),
            ["13: `A` stands twice in this form"]
        );
        assert_eq!(
            body(
                "  - type: dropdown\n    attributes:\n      label: C\n      options:\n\
                 \x20       - One\n        - One\n"
            ),
            ["11: `One` stands twice in this form"]
        );
    }

    #[test]
    fn refuses_a_wrong_id_and_a_wrong_switch() {
        assert_eq!(
            body(&INPUT.replace("id: a", "id: a b")),
            ["7: an ID holds only letters, digits, `-` and `_`"]
        );
        assert_eq!(
            body(&format!("{INPUT}    validations:\n      required: maybe\n")),
            ["11: the value is neither `true` nor `false`"]
        );
    }

    #[test]
    fn refuses_a_form_that_asks_nothing() {
        assert_eq!(
            body("  - type: markdown\n    attributes:\n      value: Text\n"),
            ["6: the form has no field to fill in"]
        );
    }

    #[test]
    fn reports_a_file_that_is_no_yaml_with_its_line() {
        let found = messages(check("form.yml", "name: A: B\n"));
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("1: "), "{found:?}");
    }

    #[test]
    fn checks_the_settings() {
        let link = "contact_links:\n  - name: A\n    url: https://example.org\n    about: B\n";
        let valid = format!("blank_issues_enabled: false\n{link}");
        assert_eq!(
            messages(check_config("config.yml", &valid)),
            Vec::<String>::new()
        );
        let broken = "blank_issues_enabled: no\ncontact_links:\n  - name: A\n    url: x\n";
        assert_eq!(
            messages(check_config("config.yml", broken)),
            [
                "1: the value is neither `true` nor `false`",
                "3: the key `about` is missing",
                "4: the address does not start with `https://`",
            ]
        );
    }
}
