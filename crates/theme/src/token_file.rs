// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Source spans for token diagnostics within the validated portable document.

use std::ops::Range;

use flieder_design::ThemeDocumentError;
use flieder_design::ThemeExtension;
use toml::Spanned;
use toml::de::DeTable;
use toml::de::DeValue;

use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::manifest::MANIFEST_NAME;
use crate::manifest::SCHEMA;
use crate::manifest::Spurwerk;

const COMPONENT: &str = "component";

/// A profile with the original spans of each group.
pub(crate) struct Document<'a> {
    text: &'a str,
    table: DeTable<'a>,
}

/// One line that sets a value.
pub(crate) struct Entry<'a> {
    text: &'a str,
    pub(crate) group: &'a str,
    /// The component whose part the value is for, in the group of component tokens.
    component: Option<&'a str>,
    pub(crate) key: &'a str,
    pub(crate) value: &'a DeValue<'a>,
    span: Range<usize>,
}

/// A line of a file in a theme pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePlace {
    /// Name of the file in the pack.
    pub file: String,
    /// Line number, starting at 1.
    pub line: usize,
}

impl<'a> Document<'a> {
    pub(crate) fn parse(text: &'a str) -> Result<Self, ThemeError> {
        error::check_size(MANIFEST_NAME, text)?;
        let table = DeTable::parse(text)
            .map_err(|error| error::syntax(MANIFEST_NAME, text, &error))?
            .into_inner();
        // Check the source schema before Flieder can upgrade it in memory.
        if field(&table, "schema")
            .and_then(DeValue::as_integer)
            .and_then(|value| u32::from_str_radix(value.as_str(), value.radix()).ok())
            != Some(SCHEMA)
        {
            return Err(error::at(
                MANIFEST_NAME,
                text,
                0,
                ThemeProblem::Value("Flieder schema 2"),
            ));
        }
        Ok(Self { text, table })
    }

    pub(crate) fn problem(&self, cause: &ThemeDocumentError) -> ThemeError {
        let path = cause.location();
        let problem = ThemeProblem::Syntax(cause.to_string());
        if let Some(name) = path
            .strip_prefix("$.extensions.")
            .and_then(|path| path.strip_prefix(Spurwerk::NAMESPACE))
            .and_then(|path| path.strip_prefix(".data.tokens."))
            && let Some(entry) = self
                .entries(&mut Vec::new())
                .into_iter()
                .find(|entry| entry.name() == name)
        {
            if entry.value.as_float().is_some() {
                return entry.error(ThemeProblem::Value("a finite number"));
            }
            return entry.error(problem);
        }
        let offset = self.table.get(path).map_or(0, |value| value.span().start);
        error::at(MANIFEST_NAME, self.text, offset, problem)
    }

    fn tokens(&self) -> Option<&DeTable<'a>> {
        let path = ["extensions", Spurwerk::NAMESPACE, "data", "tokens"];
        path.into_iter()
            .try_fold(&self.table, |table, key| field(table, key)?.as_table())
    }

    /// Every value of the file with its group; a value outside a group is a problem.
    pub(crate) fn entries(&'a self, problems: &mut Vec<ThemeError>) -> Vec<Entry<'a>> {
        let mut entries = Vec::new();
        let mut refuse = |span: Range<usize>, expected| {
            let problem = ThemeProblem::Value(expected);
            problems.push(error::at(MANIFEST_NAME, self.text, span.start, problem));
        };
        let Some(tokens) = self.tokens() else {
            return entries;
        };
        for (group, content) in tokens {
            let Some(roles) = content.get_ref().as_table() else {
                refuse(group.span(), "a group of tokens, such as `[surface]`");
                continue;
            };
            if group.get_ref() != COMPONENT {
                entries.extend(self.group_entries(group.get_ref(), None, roles));
                continue;
            }
            for (component, content) in roles {
                let Some(parts) = content.get_ref().as_table() else {
                    let expected = "the tokens of a component, such as `[component.button]`";
                    refuse(component.span(), expected);
                    continue;
                };
                let component = Some(component.get_ref().as_ref());
                entries.extend(self.group_entries(group.get_ref(), component, parts));
            }
        }
        entries
    }

    fn group_entries(
        &'a self,
        group: &'a str,
        component: Option<&'a str>,
        values: &'a DeTable<'a>,
    ) -> impl Iterator<Item = Entry<'a>> {
        values.iter().map(move |(key, value)| Entry {
            text: self.text,
            group,
            component,
            key: key.get_ref(),
            value: value.get_ref(),
            span: key.span(),
        })
    }
}

impl Entry<'_> {
    /// The full name of the token.
    pub(crate) fn name(&self) -> String {
        match self.component {
            Some(component) => format!("{}.{component}.{}", self.group, self.key),
            None => format!("{}.{}", self.group, self.key),
        }
    }

    pub(crate) fn place(&self) -> ThemePlace {
        ThemePlace {
            file: MANIFEST_NAME.to_owned(),
            line: error::line(self.text, self.span.start),
        }
    }

    pub(crate) fn error(&self, problem: ThemeProblem) -> ThemeError {
        error::at(MANIFEST_NAME, self.text, self.span.start, problem)
    }
}

fn field<'a, 'text>(table: &'a DeTable<'text>, key: &str) -> Option<&'a DeValue<'text>> {
    table.get(key).map(Spanned::get_ref)
}
