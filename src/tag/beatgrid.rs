// Copyright (c) 2026 Jan Holthuis <jan.holthuis@rub.de>
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! The `Serato BeatGrid` tag stores the beatgrid markers.

use super::format::{Tag, enveloped, flac, id3, mp4};
use super::generic::Version;
use super::util::{take_version, write_version};
use crate::error::Error;
use crate::util::{Res, parse_all};
use nom::Parser;
use std::io;

/// Represents the terminal beatgrid marker in the `Serato BeatGrid` tag.
///
/// The last beatgrid marker always has to be a terminal one. This is also the case if the tag only
/// contains a single beatgrid marker.
#[derive(Debug, Clone)]
pub struct TerminalMarker {
    /// The position in seconds.
    pub position: f32,
    /// The track's beats per minute (BPM).
    pub bpm: f32,
}

/// Represents a non-terminal beatgrid marker in the `Serato BeatGrid` tag.
///
/// All beatgrid markers before the last one are non-terminal beatgrid markers.
#[derive(Debug, Clone)]
pub struct NonTerminalMarker {
    /// The position in seconds.
    pub position: f32,
    /// The number of beats between this marker and the next one (inclusive).
    pub beats_till_next_marker: u32,
}

/// Represents the `Serato BeatGrid` tag.
///
/// It stores the Beatgrid as a sequence of zero or more [non-terminal beatgrid markers](NonTerminalMarker) and
/// a single [terminal beatgrid marker](TerminalMarker).
///
/// If the track has not been analyzed, the beatgrid is empty and contains no markers at all.
///
/// # Example
///
/// ```
/// use triseratops::tag::{Beatgrid, format::id3::ID3Tag};
///
/// // First, read the tag data from the ID3 GEOB tag (the tag name can be accessed using the
/// // Beatgrid::ID3_TAG), then parse the data like this:
/// fn parse(data: &[u8]) {
///     let content = Beatgrid::parse_id3(data).expect("Failed to parse data!");
///     println!("{:?}", content);
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Beatgrid {
    /// The analysis version.
    pub version: Version,
    /// Zero or more non-terminal beatgrid markers.
    pub non_terminal_markers: Vec<NonTerminalMarker>,
    /// The terminal beatgrid marker, or `None` if the beatgrid is empty.
    ///
    /// If this is `None`, [`non_terminal_markers`](Self::non_terminal_markers) has to be empty, too.
    /// Otherwise, writing the tag fails with [`Error::MissingTerminalMarker`].
    pub terminal_marker: Option<TerminalMarker>,
    /// A single footer byte that is apparently random (?), or `None` if the tag ends without one.
    pub footer: Option<u8>,
}

impl Tag for Beatgrid {
    const NAME: &'static str = "Serato BeatGrid";

    fn parse(input: &[u8]) -> Result<Self, Error> {
        let autotags = parse_all(take_beatgrid, input)?;
        Ok(autotags)
    }

    fn write(&self, writer: &mut impl io::Write) -> Result<usize, Error> {
        write_beatgrid(writer, self)
    }
}

impl id3::ID3Tag for Beatgrid {}
impl enveloped::EnvelopedTag for Beatgrid {}
impl flac::FLACTag for Beatgrid {
    const FLAC_COMMENT: &'static str = "SERATO_BEATGRID";
}
impl mp4::MP4Tag for Beatgrid {
    const MP4_ATOM_FREEFORM_NAME: &'static str = "beatgrid";
}

/// Returns a non-terminal beatgrid marker parsed from the input slice.
fn take_non_terminal_marker(input: &[u8]) -> Res<&[u8], NonTerminalMarker> {
    let (input, position) = nom::number::complete::be_f32(input)?;
    let (input, beats_till_next_marker) = nom::number::complete::be_u32(input)?;
    Ok((
        input,
        NonTerminalMarker {
            position,
            beats_till_next_marker,
        },
    ))
}

/// Returns a terminal beatgrid marker parsed from the input slice.
fn take_terminal_marker(input: &[u8]) -> Res<&[u8], TerminalMarker> {
    let (input, position) = nom::number::complete::be_f32(input)?;
    let (input, bpm) = nom::number::complete::be_f32(input)?;
    Ok((input, TerminalMarker { position, bpm }))
}

/// Returns the non-terminal markers and the terminal marker parsed from the input slice.
///
/// The markers are preceded by the number of *all* markers, i.e., including the terminal one. If
/// that number is zero, the beatgrid is empty and there is no terminal marker either.
fn take_markers(input: &[u8]) -> Res<&[u8], (Vec<NonTerminalMarker>, Option<TerminalMarker>)> {
    let (input, num_markers) = nom::number::complete::be_u32(input)?;
    let Some(num_non_terminal_markers) = num_markers.checked_sub(1) else {
        return Ok((input, (Vec::new(), None)));
    };

    let (input, non_terminal_markers) =
        nom::multi::count(take_non_terminal_marker, num_non_terminal_markers as usize)
            .parse(input)?;
    let (input, terminal_marker) = take_terminal_marker(input)?;
    Ok((input, (non_terminal_markers, Some(terminal_marker))))
}

#[test]
fn test_take_markers() {
    // No markers
    let (input, (non_terminal_markers, terminal_marker)) =
        take_markers(&[0x00, 0x00, 0x00, 0x00, 0x12]).unwrap();
    assert_eq!(input, &[0x12]);
    assert!(non_terminal_markers.is_empty());
    assert!(terminal_marker.is_none());

    // One non-terminal marker (0.5s, 4 beats) and the terminal marker (2.0s, 120 BPM)
    let data = [
        0x00, 0x00, 0x00, 0x02, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x40, 0x00, 0x00,
        0x00, 0x42, 0xF0, 0x00, 0x00, 0x12,
    ];
    let (input, (non_terminal_markers, terminal_marker)) = take_markers(&data).unwrap();
    assert_eq!(input, &[0x12]);
    assert_eq!(non_terminal_markers.len(), 1);
    assert_eq!(non_terminal_markers[0].position, 0.5);
    assert_eq!(non_terminal_markers[0].beats_till_next_marker, 4);
    let terminal_marker = terminal_marker.unwrap();
    assert_eq!(terminal_marker.position, 2.0);
    assert_eq!(terminal_marker.bpm, 120.0);

    // Truncated marker count
    assert!(take_markers(&[0xC0, 0xFF, 0xEE]).is_err());
    // Missing terminal marker
    assert!(take_markers(&[0x00, 0x00, 0x00, 0x01, 0x12]).is_err());
    // Fewer markers than announced
    assert!(take_markers(&[0x89, 0xAB, 0xCD, 0xEF, 0x12]).is_err());
}

/// Take a [`Beatgrid` struct] parsed from the input slice.
fn take_beatgrid(input: &[u8]) -> Res<&[u8], Beatgrid> {
    let (input, version) = take_version(input)?;
    let (input, (non_terminal_markers, terminal_marker)) = take_markers(input)?;
    // Some files lack the footer byte.
    let (input, footer) = nom::combinator::opt(nom::number::complete::u8).parse(input)?;

    let beatgrid = Beatgrid {
        version,
        non_terminal_markers,
        terminal_marker,
        footer,
    };
    Ok((input, beatgrid))
}

pub fn write_non_terminal_marker(
    writer: &mut impl io::Write,
    marker: &NonTerminalMarker,
) -> Result<usize, Error> {
    let mut bytes_written = writer.write(&marker.position.to_be_bytes())?;
    bytes_written += writer.write(&marker.beats_till_next_marker.to_be_bytes())?;
    Ok(bytes_written)
}

pub fn write_terminal_marker(
    writer: &mut impl io::Write,
    marker: &TerminalMarker,
) -> Result<usize, Error> {
    let mut bytes_written = writer.write(&marker.position.to_be_bytes())?;
    bytes_written += writer.write(&marker.bpm.to_be_bytes())?;
    Ok(bytes_written)
}

pub fn write_beatgrid(writer: &mut impl io::Write, beatgrid: &Beatgrid) -> Result<usize, Error> {
    // The last marker is always parsed as the terminal one, so non-terminal markers can't be stored
    // without it.
    if beatgrid.terminal_marker.is_none() && !beatgrid.non_terminal_markers.is_empty() {
        return Err(Error::MissingTerminalMarker);
    }

    let mut bytes_written = write_version(writer, beatgrid.version)?;
    let num_markers =
        beatgrid.non_terminal_markers.len() as u32 + u32::from(beatgrid.terminal_marker.is_some());
    bytes_written += writer.write(&num_markers.to_be_bytes())?;
    for marker in &beatgrid.non_terminal_markers {
        bytes_written += write_non_terminal_marker(writer, marker)?;
    }
    if let Some(marker) = &beatgrid.terminal_marker {
        bytes_written += write_terminal_marker(writer, marker)?;
    }
    if let Some(footer) = beatgrid.footer {
        bytes_written += writer.write(&[footer])?;
    }
    Ok(bytes_written)
}

#[test]
fn test_write_beatgrid_missing_terminal_marker() {
    let beatgrid = Beatgrid {
        version: Version { major: 1, minor: 0 },
        non_terminal_markers: vec![NonTerminalMarker {
            position: 0.5,
            beats_till_next_marker: 4,
        }],
        terminal_marker: None,
        footer: None,
    };
    let mut output = Vec::new();
    assert!(matches!(
        write_beatgrid(&mut output, &beatgrid),
        Err(Error::MissingTerminalMarker)
    ));
    assert!(output.is_empty());
}
