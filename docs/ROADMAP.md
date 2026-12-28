# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Bytes is the library every reader and writer of a binary format builds on, such as sony and xbreak. It
is finished when no format reads a byte, a count of bytes or an integer through code of its own.

## Requirements

- A value of too few or too many bytes is an error with both counts, and never a zero, a padded value
  or a shortened one.
- An integer of any length is a type, and it crosses into a number of Rust only where no value is lost.
- Every type reads as hexadecimal text and crosses serde.
- The library knows no format: no alignment, no base an offset is counted from, no meaning of a byte.
- The library has no unsafe code and depends on nothing but serde and `domain_driven_design_application`.

## Approach

One family of crates, `bytes`, of one crate with the layer of the domain and no port.
