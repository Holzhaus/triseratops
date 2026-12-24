// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Various helper utilities for simplify parsing.

use crate::error::Error;
use nom::Parser;
use nom::bytes::complete::take_until;

pub(crate) type Res<T, U> = nom::IResult<T, U, nom_language::error::VerboseError<T>>;

/// Runs the parser on the whole input and converts `nom` errors into [`Error`].
///
/// Returns an error if the parser does not consume all of the input.
pub(crate) fn parse_all<'a, T>(
    parser: impl FnMut(&'a [u8]) -> Res<&'a [u8], T>,
    input: &'a [u8],
) -> Result<T, Error> {
    nom::combinator::all_consuming(parser)
        .parse(input)
        .map(|(_, value)| value)
        .map_err(Error::from_nom)
}

#[test]
fn test_parse_all() {
    assert_eq!(parse_all(take_utf8, &[0x41, 0x42, 0x00]).unwrap(), "AB");
    assert!(parse_all(take_utf8, &[0x41, 0x42, 0x00, 0x43]).is_err());
    assert!(parse_all(take_utf8, &[0x41, 0x42]).is_err());
}

pub(crate) const NULL: &[u8] = &[0x00];

/// Returns the input slice until the first occurrence of a null byte.
pub(crate) fn take_until_nullbyte(input: &[u8]) -> Res<&[u8], &[u8]> {
    take_until(NULL)(input)
}

#[test]
fn test_take_until_nullbyte() {
    assert_eq!(
        take_until_nullbyte(&[0x41, 0x42, 0x00]),
        Ok((&[0x00][..], &[0x41, 0x42][..]))
    );
    assert_eq!(
        take_until_nullbyte(&[0x01, 0x02, 0x00, 0xFF]),
        Ok((&[0x00, 0xFF][..], &[0x01, 0x02][..]))
    );
    assert!(take_until_nullbyte(&[0xAB, 0xCD]).is_err());
}

pub(crate) fn parse_utf8(input: &[u8]) -> Res<&[u8], &str> {
    std::str::from_utf8(input)
        .map(|s| (&b""[..], s))
        .map_err(|_| nom::Err::Incomplete(nom::Needed::Unknown))
}

#[test]
fn test_parse_utf8() {
    assert_eq!(parse_utf8(&[0x41, 0x42]), Ok((&b""[..], "AB")));
}

pub(crate) fn take_utf8(input: &[u8]) -> Res<&[u8], &str> {
    let (input, data) = take_until_nullbyte(input)?;
    let (_, value) = parse_utf8(data)?;
    let (input, _) = nom::bytes::complete::take(1usize)(input)?;
    Ok((input, value))
}

#[test]
fn test_take_utf8() {
    assert_eq!(take_utf8(&[0x41, 0x42, 0x00]), Ok((&b""[..], "AB")));
}
