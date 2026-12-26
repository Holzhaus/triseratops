// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Error types and helper functions.

use nom_language::error::{VerboseError, VerboseErrorKind};

/// Error enumerates all possible errors returned by this library.
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// Represents an generic parse error.
    #[error("Generic parse error")]
    ParseError,

    /// Thrown when trying to parse a tag with an unsupported tag format.
    #[error("Unsupported tag format")]
    UnsupportedTagFormat,

    /// Represents a parse error with details about what went wrong.
    #[error("Verbose parse error")]
    VerboseParseError {
        /// The remaining input at the point of failure and the kind of each error, starting with
        /// the innermost one.
        errors: Vec<(Vec<u8>, ParseErrorKind)>,
    },

    /// Represents decode error.
    #[error("Failed to encode base64 data")]
    Base64EncodeError { source: base64::EncodeSliceError },

    /// Represents decode error.
    #[error("Malformed base64 data")]
    Base64DecodeError { source: base64::DecodeError },

    /// Represents decode error.
    #[error("Invalid Base64 length")]
    Base64InvalidLengthError { length: usize },

    /// Represents decode error.
    #[error("Malformed envelope content")]
    EnvelopeParseError,

    /// Represents decode error.
    #[error("Envelope name mismatch")]
    EnvelopeNameMismatch { expected: String, actual: String },

    /// Happens when trying to write tag data even though no data is available.
    #[error("No tag data available")]
    NoTagDataAvailable,

    /// Happens when trying to write a beatgrid that has non-terminal markers but no terminal one.
    #[error("Beatgrid has non-terminal markers but no terminal marker")]
    MissingTerminalMarker,

    /// Represents all other cases of `std::io::Error`.
    #[error(transparent)]
    IOError(#[from] std::io::Error),
}

/// Describes a single entry of [`Error::VerboseParseError`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// Describes what was being parsed when the error occurred.
    Context(&'static str),

    /// The given character was expected.
    Char(char),

    /// Human-readable description of the parsing step that failed.
    ///
    /// The text is meant for diagnostics only and may change between releases.
    Parser(String),
}

impl ParseErrorKind {
    fn from_nom(kind: VerboseErrorKind) -> Self {
        match kind {
            VerboseErrorKind::Context(context) => Self::Context(context),
            VerboseErrorKind::Char(chr) => Self::Char(chr),
            VerboseErrorKind::Nom(kind) => Self::Parser(kind.description().to_owned()),
        }
    }
}

impl Error {
    /// Converts an error returned by a `nom` parser.
    ///
    /// This is deliberately not a `From` implementation, because that would make `nom` types part
    /// of the public API.
    pub(crate) fn from_nom(error: nom::Err<VerboseError<&[u8]>>) -> Self {
        match error {
            nom::Err::Error(err) | nom::Err::Failure(err) => {
                let errors = err
                    .errors
                    .into_iter()
                    .map(|(data, kind)| (data.to_owned(), ParseErrorKind::from_nom(kind)))
                    .collect();
                Self::VerboseParseError { errors }
            }
            nom::Err::Incomplete(_needed) => Self::ParseError,
        }
    }
}

#[test]
fn test_from_nom() {
    use nom::error::ErrorKind;

    let error = Error::from_nom(nom::Err::Error(VerboseError {
        errors: vec![
            (&[0x01][..], VerboseErrorKind::Nom(ErrorKind::Tag)),
            (&[0x00, 0x01][..], VerboseErrorKind::Context("header")),
        ],
    }));
    let Error::VerboseParseError { errors } = error else {
        panic!("unexpected error: {error:?}");
    };
    assert_eq!(
        errors,
        vec![
            (vec![0x01], ParseErrorKind::Parser("Tag".to_owned())),
            (vec![0x00, 0x01], ParseErrorKind::Context("header")),
        ]
    );

    let error = Error::from_nom(nom::Err::Incomplete(nom::Needed::Unknown));
    assert!(matches!(error, Error::ParseError));
}
