// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading enums whose kind is a member beside the others, without holding the object back until the
//! kind is known.

use std::mem;

use serde::Deserialize;
use serde::Deserializer;
use serde::de::Error;

/// One member of an object.
#[derive(Clone, Debug, PartialEq)]
pub enum Member<T> {
    /// The object does not have it, or its value was taken.
    Absent,
    /// It is `null`.
    Null,
    /// Its value.
    Value(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Member<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Option::deserialize(deserializer)?;
        Ok(value.map_or(Self::Null, Self::Value))
    }
}

impl<T> Member<T> {
    /// A member that the object does not have.
    #[must_use]
    pub const fn absent() -> Self {
        Self::Absent
    }

    /// Takes the value of a member that the object must have. `name` is that of the field.
    ///
    /// # Errors
    ///
    /// The error names the member that is missing or `null`.
    pub fn required<E: Error>(&mut self, name: &str) -> Result<T, E> {
        let refused = |what| E::custom(format_args!("{what} field `{}`", camel_case(name)));
        match mem::replace(self, Self::Absent) {
            Self::Absent => Err(refused("missing")),
            Self::Null => Err(refused("no value in the")),
            Self::Value(value) => Ok(value),
        }
    }

    /// Takes the value of a member that the object may leave out or have as `null`.
    #[must_use]
    pub fn optional(&mut self) -> Option<T> {
        match mem::replace(self, Self::Absent) {
            Self::Absent | Self::Null => None,
            Self::Value(value) => Some(value),
        }
    }

    /// Takes the value of a member that the object may leave out if it is the usual one.
    ///
    /// # Errors
    ///
    /// The error names the member that is `null`.
    pub fn or_default<E: Error>(&mut self, name: &str) -> Result<T, E>
    where
        T: Default,
    {
        match self {
            Self::Absent => Ok(T::default()),
            Self::Null | Self::Value(_) => self.required(name),
        }
    }

    /// Refuses a member that nobody took, because no object of its kind has it.
    ///
    /// # Errors
    ///
    /// The error names the member.
    pub fn refuse_spare<E: Error>(&self, name: &str) -> Result<(), E> {
        if !matches!(self, Self::Absent) {
            let name = camel_case(name);
            return Err(E::custom(format_args!(
                "the field `{name}` does not belong to this kind"
            )));
        }
        Ok(())
    }
}

/// The name in the JSON of a field of the code.
fn camel_case(name: &str) -> String {
    let mut words = name.split('_');
    let first = words.next().unwrap_or_default().to_owned();
    words.fold(first, |mut name, word| {
        let mut letters = word.chars();
        name.extend(letters.next().map(|letter| letter.to_ascii_uppercase()));
        name + letters.as_str()
    })
}

/// Implements `Deserialize` for an enum whose kind is the member `by` of a flat object.
///
/// The members of all kinds come first with their types, then each kind with those that it has in
/// up to three lists: the ones it needs, the ones that are an `Option`, and the ones with a default.
#[macro_export]
macro_rules! deserialize_tagged {
    (
        $name:ident $(<$parameter:ident>)? by $tag:ident {
            $($member:ident: $type:ty,)+
        }
        $($kind:ident {
            $($required:ident),* $(; $($optional:ident),* $(; $($usual:ident),+)?)?
        })+
    ) => {
        impl<'de $(, $parameter: serde::Deserialize<'de>)?> serde::Deserialize<'de>
            for $name $(<$parameter>)?
        {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                use $crate::api::Member;

                #[derive(serde::Deserialize)]
                #[serde(rename_all = "camelCase")]
                enum Kind {
                    $($kind,)+
                }

                #[derive(serde::Deserialize)]
                #[serde(rename_all = "camelCase", deny_unknown_fields)]
                struct Members $(<$parameter>)? {
                    $tag: Kind,
                    $(
                        #[serde(default = "Member::absent")]
                        $member: Member<$type>,
                    )+
                }

                let mut members = Members::deserialize(deserializer)?;
                let value = match members.$tag {
                    $(
                        Kind::$kind => Self::$kind {
                            $($required: members.$required.required(stringify!($required))?,)*
                            $(
                                $($optional: members.$optional.optional(),)*
                                $($($usual: members.$usual.or_default(stringify!($usual))?,)+)?
                            )?
                        },
                    )+
                };
                $(members.$member.refuse_spare(stringify!($member))?;)+
                Ok(value)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    #[derive(Debug, PartialEq)]
    enum Animal {
        Bird {
            wing_span: u8,
            name: Option<u8>,
            legs: u8,
        },
        Fish,
    }

    crate::deserialize_tagged! {
        Animal by kind {
            wing_span: u8,
            name: u8,
            legs: u8,
        }
        Bird { wing_span; name; legs }
        Fish {}
    }

    fn read(json: &str) -> Result<Animal, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    #[test]
    fn the_kind_may_stand_anywhere() {
        let bird = |name, legs| {
            let wing_span = 3;
            Ok(Animal::Bird {
                wing_span,
                name,
                legs,
            })
        };
        for (json, animal) in [
            (r#"{"kind":"bird","wingSpan":3}"#, bird(None, 0)),
            (
                r#"{"legs":2,"name":7,"wingSpan":3,"kind":"bird"}"#,
                bird(Some(7), 2),
            ),
            (r#"{"name":null,"kind":"bird","wingSpan":3}"#, bird(None, 0)),
            (r#"{"kind":"fish"}"#, Ok(Animal::Fish)),
        ] {
            assert_eq!(read(json), animal, "{json}");
        }
    }

    #[test]
    fn an_object_has_the_members_of_its_kind() {
        for (json, told) in [
            (r#"{"kind":"bird"}"#, "missing field `wingSpan`"),
            (r#"{"wingSpan":3}"#, "missing field `kind`"),
            (
                r#"{"kind":"fish","wingSpan":3}"#,
                "`wingSpan` does not belong",
            ),
            (r#"{"kind":"fish","name":null}"#, "`name` does not belong"),
            (r#"{"kind":"fish","fins":3}"#, "unknown field `fins`"),
            (
                r#"{"kind":"bird","wingSpan":null}"#,
                "no value in the field",
            ),
            (
                r#"{"kind":"bird","wingSpan":3,"legs":null}"#,
                "no value in the field `legs`",
            ),
            (r#"{"kind":"fish","kind":"fish"}"#, "duplicate field"),
        ] {
            let error = read(json).unwrap_err();
            assert!(error.contains(told), "{json}: {error}");
        }
    }

    #[test]
    fn an_unknown_member_is_refused_before_it_is_read() {
        let json = r#"{"kind":"fish","fins":[0,0,0"#;
        assert!(read(json).unwrap_err().contains("unknown field `fins`"));
    }
}
