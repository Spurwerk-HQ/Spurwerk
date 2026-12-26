// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines of a token file that set values.

use std::ops::Range;

use spwk_shared_kernel::api::BoundedList;
use spwk_shared_kernel::api::LineStarts;
use toml::de::DeTable;
use toml::de::DeValue;

use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;

const COMPONENT: &str = "component";

/// One file that sets tokens.
#[derive(Clone, Copy, Debug)]
pub struct TokenFile<'a> {
    /// The name that messages use.
    pub name: &'a str,
    /// The text, in TOML.
    pub text: &'a str,
}

/// A token file whose TOML is sound.
pub(crate) struct Document<'a> {
    file: &'a TokenFile<'a>,
    lines: LineStarts,
    table: DeTable<'a>,
}

/// One line that sets a value.
pub(crate) struct Entry<'a> {
    document: &'a Document<'a>,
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
    pub(crate) fn parse(file: &'a TokenFile<'a>) -> Result<Self, ThemeError> {
        error::check_limits(file.name, file.text)?;
        let table = DeTable::parse(file.text)
            .map_err(|error| error::syntax(file.name, file.text, &error))?
            .into_inner();
        Ok(Self {
            file,
            lines: LineStarts::of(file.text),
            table,
        })
    }

    /// The refusal of a pack for a problem at `offset`, in bytes, of this file.
    fn error(&self, offset: usize, problem: ThemeProblem) -> ThemeError {
        error::at_line(self.file.name, self.lines.line_at(offset), problem)
    }

    /// Every value of the file with its group; a value outside a group is a problem.
    pub(crate) fn entries(&'a self, problems: &mut BoundedList<ThemeError>) -> Vec<Entry<'a>> {
        let mut entries = Vec::new();
        let mut refuse = |span: Range<usize>, expected| {
            let problem = ThemeProblem::Value(expected);
            problems.push(self.error(span.start, problem));
        };
        for (group, content) in &self.table {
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
            document: self,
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
            file: self.document.file.name.to_owned(),
            line: self.document.lines.line_at(self.span.start),
        }
    }

    pub(crate) fn error(&self, problem: ThemeProblem) -> ThemeError {
        self.document.error(self.span.start, problem)
    }
}
