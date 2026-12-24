// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! The `Serato RelVolAd` tag stores the analysis version.

use super::format::{Tag, enveloped, flac, mp4};
use super::generic::Version;
use super::util::{take_version, write_version};
use crate::error::Error;
use crate::util::Res;
use nom::Parser;
use std::io;

/// Represents the  `Serato RelVolAd` tag.
///
/// **Note:** This tag has not been reverse-engineered yet. Judging from the name it contains
/// information about relative volume adjustments, but at this point that is just speculation.
///
/// # Example
///
/// ```
/// use triseratops::tag::{RelVolAd, format::flac::FLACTag};
///
/// // First, read the tag data from the FLAC VORBIS_COMMENT (the tag name can be accessed using the
/// // RelVolAd::FLAC_TAG), then parse the data like this:
/// fn parse(data: &[u8]) {
///     let content = RelVolAd::parse_flac(data).expect("Failed to parse data!");
///     println!("{:?}", content);
/// }
/// ```
#[derive(Debug)]
pub struct RelVolAd {
    /// The `RelVolAd` version.
    pub version: Version,
    /// The data (not reverse-engineered yet)
    pub data: Vec<u8>,
}

impl Tag for RelVolAd {
    const NAME: &'static str = "Serato RelVolAd";

    fn parse(input: &[u8]) -> Result<Self, Error> {
        let (_, overview) = nom::combinator::all_consuming(take_relvolad).parse(input)?;
        Ok(overview)
    }

    fn write(&self, writer: &mut impl io::Write) -> Result<usize, Error> {
        write_relvolad(writer, self)
    }
}

impl enveloped::EnvelopedTag for RelVolAd {}
impl flac::FLACTag for RelVolAd {
    const FLAC_COMMENT: &'static str = "SERATO_RELVOL";
}
impl mp4::MP4Tag for RelVolAd {
    const MP4_ATOM_FREEFORM_NAME: &'static str = "relvol";
}

fn take_relvolad(input: &[u8]) -> Res<&[u8], RelVolAd> {
    let (input, version) = take_version(input)?;
    let (input, data) = nom::combinator::rest(input)?;
    let data = data.to_owned();

    let relvolad = RelVolAd { version, data };
    Ok((input, relvolad))
}

fn write_relvolad(writer: &mut impl io::Write, relvolad: &RelVolAd) -> Result<usize, Error> {
    let mut bytes_written = write_version(writer, relvolad.version)?;
    bytes_written += writer.write(relvolad.data.as_slice())?;
    Ok(bytes_written)
}
