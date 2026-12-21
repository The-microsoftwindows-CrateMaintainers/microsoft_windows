//! In-memory data model and collection for Microsoft Windows release metadata.
//!
<<<<<<< HEAD
//! `microsoft_windows` provides types for describing Windows releases and
//! for storing those releases safely in memory. It validates release names,
//! build labels, NT versions, internal build numbers, and release years.
//! Values are checked before they become part of a record, and updates are
//! designed so that a failed change does not leave a partially valid release
//! behind.
//!
//! This crate is a data model, not a Windows system API. It does not inspect
//! registry values, read operating-system state, change system files, install
//! software, or otherwise modify the running Windows installation. The official
//! API is also not intended to send release data to a server or service.
//! Future features may read local system data, but network transmission and
//! system modification remain outside the library's intended behavior.
//!
//! The main model is [`MicrosoftWindows`]. Use [`MicrosoftWindows::release`]
//! to construct a record from validated or raw user input. Individual fields
//! can be read with [`MicrosoftWindows::get_field`] and changed with
//! [`MicrosoftWindows::set_field`]. Use [`Releases`] when multiple release
//! records must be kept together and addressed by their derived display labels.
//!
//! [`Version`] preserves major and minor NT-version components as separate
//! numbers. This is important because floating-point values cannot reliably
//! distinguish values such as `6.1` and `6.10`. [`NonBlank`] and the numeric
//! wrapper types ensure that accepted text and integer fields satisfy basic
//! non-empty and non-zero constraints.
//!
//! See the [README](https://github.com/vanna2017code/microsoft_windows/blob/main/README.md)
//! for examples and API details. The
//! [don't-worry guide](https://github.com/vanna2017code/microsoft_windows/blob/main/dont-worry.md)
//! explains the project's current data, network, and system behavior in more
//! detail. Those documents are intended for users who need a clear statement
//! about scope and safety.
//!
//! # Error handling
//!
//! Validation failures are represented by [`FieldSetError`], field-name
//! failures are represented by [`FieldGetError`], and collection operations
//! can return [`ReleasesError`]. Callers should match these result values when
//! user input or external configuration may contain invalid data.
//!
//! # Collection behavior
//!
//! [`Releases`] uses a `HashMap` internally. Keys are derived from a release's
//! name and build label, so callers do not need to choose a separate identifier.
//! Re-keying occurs after a successful name or build edit, while failed edits
//! restore the original entry and label.
=======
//! `microsoft_windows` validates names, build labels, NT versions, internal
//! build numbers, and release years. It does not query or modify Windows.
//! Future features may read system data, but official functions are not
//! permitted to send data to servers or modify, add, or delete system
//! components.
//!
//! See the [README](https://github.com/vanna2017code/microsoft_windows/blob/main/README.md)
//! for examples and API details. See [the don't-worry guide](https://github.com/vanna2017code/microsoft_windows/blob/main/dont-worry.md)
//! for the project's current data, network, and system behavior.
>>>>>>> ca78543 (some new files)

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt;
use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// An error returned while reading a field from a release.
<<<<<<< HEAD
///
/// This error is used when a field name is not supported by
/// [`MicrosoftWindows::get_field`]. It deliberately does not expose any
/// partially decoded value: unsupported field names return the error instead
/// of a guessed or default string.
///
/// Supported field names are `name`, `build`, `internal_version`,
/// `internal_build`, `internal_verstring`, and `year`.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, thiserror::Error)]
pub enum FieldGetError {
    #[error("CRITICAL ERROR: Invalid field")]
    InvalidFieldAccess,
}

/// An error returned while validating or assigning a release field.
<<<<<<< HEAD
///
/// Variants distinguish an unsupported field/type combination from a
/// zero, blank, malformed, or out-of-range value. The distinction helps
/// callers show useful validation messages without inspecting raw input
/// themselves.
///
/// A successful return means the supplied value was accepted and converted
/// into a representation that remains valid for the lifetime of the record.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, thiserror::Error)]
pub enum FieldSetError {
    #[error("CRITICAL ERROR: Invalid field, or value has the wrong type")]
    InvalidFieldSet,

    #[error("CRITICAL ERROR: New value is zero or blank")]
    SetValIsZeroOrBlank,

    #[error("CRITICAL ERROR: New value is malformed or out of range")]
    InvalidValue,
}

/// An error returned by collection operations.
<<<<<<< HEAD
///
/// Collection methods use this error for duplicate labels, missing labels,
/// and field-validation failures. Callers can match the variants to decide
/// whether to display a conflict, look up a different label, or validate
/// replacement input before trying again.
///
/// The error variants preserve enough context to explain the operation:
/// duplicate and missing errors include the affected label, and field errors
/// retain the original [`FieldSetError`] returned by the release itself.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, thiserror::Error)]
pub enum ReleasesError {
    #[error("CRITICAL ERROR: Release already exists: {0}")]
    Duplicate(String),

    #[error("CRITICAL ERROR: No such release: {0}")]
    NotFound(String),

    #[error(transparent)]
    Field(#[from] FieldSetError),
}

// ---------------------------------------------------------------------------
// Validated building blocks: once one of these exists, it is valid.
// ---------------------------------------------------------------------------

<<<<<<< HEAD
/// A string that is never empty or whitespace-only.
///
/// [`NonBlank`] stores text after trimming leading and trailing whitespace.
/// Empty strings and strings containing only whitespace are rejected in
/// [`NonBlank::new`] rather than being stored. Once created, the value cannot
/// become empty through public methods on this type.
///
/// Use [`NonBlank::as_str`] for a borrowed view or [`fmt::Display`] when
/// formatting is needed. The type implements `Clone`, `Hash`, and comparison
/// traits so it can be reused safely in records and data structures.
=======
/// A string that is never empty or whitespace-only. Stored trimmed.
>>>>>>> ca78543 (some new files)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NonBlank(String);

impl NonBlank {
    /// Creates a trimmed, whitespace-validated string.
<<<<<<< HEAD
    ///
    /// The input is converted to `String`, trimmed, and then checked for
    /// emptiness. Leading and trailing whitespace is removed in the stored
    /// value, while whitespace inside the text is preserved.
    ///
    /// Returns [`FieldSetError::SetValIsZeroOrBlank`] when the trimmed text
    /// has no characters. Callers should use this constructor for names and
    /// build labels that must contain meaningful text.
=======
>>>>>>> ca78543 (some new files)
    pub fn new(s: impl Into<String>) -> Result<Self, FieldSetError> {
        let s = s.into();
        let t = s.trim();
        if t.is_empty() {
            Err(FieldSetError::SetValIsZeroOrBlank)
        } else {
            Ok(Self(t.to_string()))
        }
    }

    /// Returns the stored text without surrounding whitespace.
<<<<<<< HEAD
    ///
    /// The returned reference is valid for the lifetime of the [`NonBlank`]
    /// value. It should be used for reading or matching text rather than for
    /// attempting in-place mutation, since the wrapper deliberately has no
    /// public mutation API.
=======
>>>>>>> ca78543 (some new files)
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NonBlank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A `major.minor` NT version. Unlike `f64`, `10.0` stays `10.0` and
/// `6.1` stays distinct from `6.10`. Never `0.0`.
<<<<<<< HEAD
///
/// The two components are stored separately as unsigned 32-bit values.
/// This makes parsing deterministic and preserves the exact major and minor
/// components for display, comparison, and later updates. For example, a
/// string of `"6.10"` is not converted to the floating-point value `6.1`.
///
/// Construct values with [`Version::new`] or parse a string with
/// [`FromStr`]. A bare integer such as `"10"` is accepted and its minor
/// component defaults to zero. The special value `0.0` is rejected.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
}

impl Version {
    /// Creates a version whose major and minor components are both preserved.
<<<<<<< HEAD
    ///
    /// The constructor accepts the components separately so callers do not
    /// need to pass through a floating-point representation. It rejects
    /// `(0, 0)` because a release record should not describe an empty
    /// or nonexistent NT version.
    ///
    /// At least one component must be non-zero. There is no other range
    /// restriction at this constructor boundary because both components use
    /// `u32`, which is the same integer width used throughout the crate.
=======
>>>>>>> ca78543 (some new files)
    pub fn new(major: u32, minor: u32) -> Result<Self, FieldSetError> {
        if major == 0 && minor == 0 {
            Err(FieldSetError::SetValIsZeroOrBlank)
        } else {
            Ok(Self { major, minor })
        }
    }
}

impl FromStr for Version {
    type Err = FieldSetError;

    /// Accepts "10.0", "6.1" or a bare "10" (minor defaults to 0).
<<<<<<< HEAD
    ///
    /// Parsing trims surrounding whitespace, splits on the first dot, and
    /// parses each component as an unsigned 32-bit integer. Extra dot
    /// components are rejected by the integer parser for the minor part.
    ///
    /// Missing minor data defaults to zero, so `"10"` becomes `10.0`.
    /// Negative, decimal, malformed, and overflow values return
    /// [`FieldSetError::InvalidValue`] instead of being silently coerced.
=======
>>>>>>> ca78543 (some new files)
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let (maj, min) = s.split_once('.').unwrap_or((s, "0"));
        let major = maj.parse().map_err(|_| FieldSetError::InvalidValue)?;
        let minor = min.parse().map_err(|_| FieldSetError::InvalidValue)?;
        Self::new(major, minor)
    }
}

impl fmt::Display for Version {
<<<<<<< HEAD
    /// Formats the version as `major.minor`.
    ///
    /// Both components are rendered with decimal integer formatting. Because
    /// the components are stored separately, formatting never loses the
    /// distinction between values such as `6.1` and `6.10`.
=======
>>>>>>> ca78543 (some new files)
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

fn nonzero_u32(n: u128) -> Result<NonZeroU32, FieldSetError> {
    if n == 0 {
        return Err(FieldSetError::SetValIsZeroOrBlank);
    }
    u32::try_from(n)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or(FieldSetError::InvalidValue)
}

fn nonzero_u16(n: u128) -> Result<NonZeroU16, FieldSetError> {
    if n == 0 {
        return Err(FieldSetError::SetValIsZeroOrBlank);
    }
    u16::try_from(n)
        .ok()
        .and_then(NonZeroU16::new)
        .ok_or(FieldSetError::InvalidValue)
}

// ---------------------------------------------------------------------------
// FieldValue: what `set_field` accepts
// ---------------------------------------------------------------------------

/// A value that can be passed to `set_field`.
<<<<<<< HEAD
///
/// The enum lets release fields accept text, unsigned integers, or floating
/// point convenience values without using `Any` or a separate setter for each
/// field. Each field accepts only the variants that match its documented
/// representation.
///
/// `String`, `&str`, `u128`, and `f64` values implement `From` for this enum,
/// so callers can generally pass them directly to either `set_field` method.
=======
>>>>>>> ca78543 (some new files)
pub enum FieldValue {
    Text(String),
    Int(u128),
    Float(f64),
}

impl From<String> for FieldValue {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}
impl From<&str> for FieldValue {
    fn from(v: &str) -> Self {
        Self::Text(v.to_string())
    }
}
impl From<u128> for FieldValue {
    fn from(v: u128) -> Self {
        Self::Int(v)
    }
}
impl From<f64> for FieldValue {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}

// ---------------------------------------------------------------------------
// MicrosoftWindows
// ---------------------------------------------------------------------------

/// A validated Microsoft Windows release record.
<<<<<<< HEAD
///
/// A record combines a non-blank name, a non-blank build label, a parsed NT
/// version, a non-zero internal build number, and a non-zero release year.
/// Fields are private and updates are routed through [`MicrosoftWindows::set_field`],
/// ensuring that public records cannot be constructed from invalid raw values.
///
/// The record type is `Clone`-enabled, allowing collection operations to keep
/// a temporary copy for rollback. Equality compares every stored field, so two
/// releases remain distinct when they differ in name, build, version, build
/// number, or year.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicrosoftWindows {
    name: NonBlank,
    build: NonBlank,
    internal_version: Version,
    internal_build: NonZeroU32,
    year: NonZeroU16,
}

impl MicrosoftWindows {
    /// Creates a validated release record from its name, build, version,
    /// internal build number, and release year.
    ///
    /// The name and build must contain text, and the numeric fields must
    /// describe non-zero values within their supported Rust widths.
    /// The one place raw input is checked. Returns an error instead of
    /// panicking, and every field of the result is valid by construction.
    pub fn release(
        name: impl Into<String>,
        build: impl Into<String>,
        internal_version: Version,
        internal_build: u32,
        year: u16,
    ) -> Result<Self, FieldSetError> {
        Ok(Self {
            name: NonBlank::new(name)?,
            build: NonBlank::new(build)?,
            internal_version,
            internal_build: NonZeroU32::new(internal_build)
                .ok_or(FieldSetError::SetValIsZeroOrBlank)?,
            year: NonZeroU16::new(year).ok_or(FieldSetError::SetValIsZeroOrBlank)?,
        })
    }

    /// Derived on demand, so it can never go stale: "10.0.22621".
    /// Returns the NT version and internal build formatted together.
<<<<<<< HEAD
    ///
    /// The string is reconstructed from the current internal version and
    /// internal build fields each time this method is called. Updating either
    /// value therefore changes the result immediately without a cached copy
    /// that might need synchronization.
=======
>>>>>>> ca78543 (some new files)
    pub fn internal_verstring(&self) -> String {
        format!("{}.{}", self.internal_version, self.internal_build)
    }

    /// The identity of a release, e.g. "Windows 7 SP1" or "Windows 7 6000".
    /// No single field is unique (Windows 10 and 11 share 10.0, service packs
    /// share their base build number), so the key is built from name + build.
    /// Returns the release name and build label joined as one display label.
<<<<<<< HEAD
    ///
    /// The label is used as the key in [`Releases`]. If the name or build
    /// changes, the collection removes the old entry and inserts the release
    /// under the newly derived label after checking for collisions.
=======
>>>>>>> ca78543 (some new files)
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.build)
    }

    /// Reads a supported field by name and returns it as text.
    ///
    /// Supported names are `name`, `build`, `internal_version`,
    /// `internal_build`, `internal_verstring`, and `year`.
<<<<<<< HEAD
    ///
    /// The returned string is suitable for display or serialization. Numeric
    /// fields are formatted as decimal strings, versions use `major.minor`,
    /// and `internal_verstring` combines the version and internal build.
    /// Derived values are not stored separately and are generated each time.
=======
>>>>>>> ca78543 (some new files)
    pub fn get_field(&self, field: &str) -> Result<String, FieldGetError> {
        Ok(match field {
            "name" => self.name.to_string(),
            "build" => self.build.to_string(),
            "internal_version" => self.internal_version.to_string(),
            "internal_build" => self.internal_build.to_string(),
            "internal_verstring" => self.internal_verstring(),
            "year" => self.year.to_string(),
            _ => return Err(FieldGetError::InvalidFieldAccess),
        })
    }

    /// On error the release is left unchanged.
    /// Validates and updates one supported field.
    ///
    /// Text, version, and integer values are accepted according to the
    /// selected field name. A failed update leaves the record unchanged.
<<<<<<< HEAD
    ///
    /// The method validates the supplied variant before replacing a field.
    /// It rejects unknown field names, mismatched value types, blank text,
    /// zero integers, malformed versions, and numeric overflow. If validation
    /// fails, no assignment is performed for that field.
=======
>>>>>>> ca78543 (some new files)
    pub fn set_field(
        &mut self,
        field: &str,
        new_val: impl Into<FieldValue>,
    ) -> Result<(), FieldSetError> {
        match (field, new_val.into()) {
            ("name", FieldValue::Text(s)) => self.name = NonBlank::new(s)?,
            ("build", FieldValue::Text(s)) => self.build = NonBlank::new(s)?,

            // "10.0" is lossless; a float like 10.0 is accepted for convenience
            // (but 6.10 as a float is 6.1, so prefer text for such versions).
            ("internal_version", FieldValue::Text(s)) => self.internal_version = s.parse()?,
            ("internal_version", FieldValue::Float(f)) => {
                self.internal_version = f.to_string().parse()?
            }

            ("internal_build", FieldValue::Int(n)) => self.internal_build = nonzero_u32(n)?,
            ("year", FieldValue::Int(n)) => self.year = nonzero_u16(n)?,

            // unknown field, or wrong value type for the field
            _ => return Err(FieldSetError::InvalidFieldSet),
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Releases: a collection keyed by the derived label
// ---------------------------------------------------------------------------

/// Releases keyed by `MicrosoftWindows::label()`. The key is derived from the
/// data, so nobody has to pick a unique field, and renames re-key safely.
/// An in-memory collection of release records keyed by their derived labels.
<<<<<<< HEAD
///
/// The collection has no disk or network persistence. It is intended for
/// short-lived applications, examples, tests, and in-memory indexing of
/// already-validated release records. A process restart recreates an empty
/// collection unless the application loads or rebuilds records separately.
=======
>>>>>>> ca78543 (some new files)
#[derive(Debug, Default)]
pub struct Releases {
    map: HashMap<String, MicrosoftWindows>,
}

impl Releases {
    /// Creates an empty release collection.
<<<<<<< HEAD
    ///
    /// The returned collection contains no records and is ready for
    /// [`Releases::insert`]. It is equivalent to the derived `Default`
    /// implementation and is provided as a descriptive API for callers.
=======
>>>>>>> ca78543 (some new files)
    pub fn new() -> Self {
        Self::default()
    }

    /// Rejects duplicates instead of silently overwriting.
    /// Inserts a release unless its derived label is already present.
    pub fn insert(&mut self, release: MicrosoftWindows) -> Result<(), ReleasesError> {
        match self.map.entry(release.label()) {
            Entry::Vacant(e) => {
                e.insert(release);
                Ok(())
            }
            Entry::Occupied(e) => Err(ReleasesError::Duplicate(e.key().clone())),
        }
    }

    /// Returns a shared reference to the release with `label`, if present.
    pub fn get(&self, label: &str) -> Option<&MicrosoftWindows> {
        self.map.get(label)
    }

    /// Removes and returns the release with `label`, if present.
    pub fn remove(&mut self, label: &str) -> Option<MicrosoftWindows> {
        self.map.remove(label)
    }

    /// Returns the number of release records in the collection.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Reports whether the collection contains no release records.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns an iterator over labels and their corresponding releases.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &MicrosoftWindows)> {
        self.map.iter()
    }

    /// Edit a release by label. If the edit changes `name` or `build`, the
    /// entry is re-keyed. On any error, the collection is left unchanged.
    /// Updates a stored release and rekeys it if name or build changes.
    ///
    /// The original entry is restored under its original label if validation
    /// fails or the new label collides with another release.
    pub fn set_field(
        &mut self,
        label: &str,
        field: &str,
        new_val: impl Into<FieldValue>,
    ) -> Result<(), ReleasesError> {
        let mut release = self
            .map
            .remove(label)
            .ok_or_else(|| ReleasesError::NotFound(label.to_string()))?;
        let before = release.clone();

        let outcome = match release.set_field(field, new_val) {
            Err(e) => Err(ReleasesError::Field(e)),
            Ok(()) => {
                let new_label = release.label();
                if new_label != label && self.map.contains_key(&new_label) {
                    Err(ReleasesError::Duplicate(new_label))
                } else {
                    Ok(new_label)
                }
            }
        };

        match outcome {
            Ok(new_label) => {
                self.map.insert(new_label, release);
                Ok(())
            }
            Err(e) => {
                self.map.insert(label.to_string(), before);
                Err(e)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn testing_release_func() -> MicrosoftWindows {
        MicrosoftWindows::release(
            "Windows 11",
            "22H2",
            Version::new(10, 0).unwrap(),
            22621,
            2022,
        )
        .unwrap()
    }

    #[test]
    fn verstring_keeps_the_zero() {
        assert_eq!(testing_release_func().internal_verstring(), "10.0.22621");
    }

    #[test]
    fn set_and_get() {
        let mut w = testing_release_func();
        w.set_field("year", 2023u128).unwrap();
        w.set_field("internal_version", "6.10").unwrap();
        assert_eq!(w.get_field("year").unwrap(), "2023");
        assert_eq!(w.internal_verstring(), "6.10.22621");
    }

    #[test]
    fn rejects_bad_values_and_stays_unchanged() {
        let mut w = testing_release_func();
        assert!(matches!(
            w.set_field("year", 0u128),
            Err(FieldSetError::SetValIsZeroOrBlank)
        ));
        assert!(matches!(
            w.set_field("name", "   "),
            Err(FieldSetError::SetValIsZeroOrBlank)
        ));
        assert!(matches!(
            w.set_field("year", 70_000u128),
            Err(FieldSetError::InvalidValue)
        ));
        assert!(matches!(
            w.set_field("year", "abc"),
            Err(FieldSetError::InvalidFieldSet)
        ));
        assert_eq!(w, testing_release_func());
    }

    #[test]
    fn same_version_and_build_are_distinct_releases() {
        let mut r = Releases::new();
        let w10 = MicrosoftWindows::release(
            "Windows 10",
            "22H2",
            Version::new(10, 0).unwrap(),
            19045,
            2022,
        )
        .unwrap();
        r.insert(w10).unwrap();
        r.insert(testing_release_func()).unwrap(); // also 10.0, no clash
        assert_eq!(r.len(), 2);
        assert!(matches!(
            r.insert(testing_release_func()),
            Err(ReleasesError::Duplicate(_))
        ));
    }

    #[test]
    fn rename_rekeys_and_collisions_roll_back() {
        let mut r = Releases::new();
        r.insert(testing_release_func()).unwrap();
        r.set_field("Windows 11 22H2", "build", "23H2").unwrap();
        assert!(r.get("Windows 11 22H2").is_none());
        assert!(r.get("Windows 11 23H2").is_some());

        let other = MicrosoftWindows::release(
            "Windows 11",
            "24H2",
            Version::new(10, 0).unwrap(),
            26100,
            2024,
        )
        .unwrap();
        r.insert(other).unwrap();
        assert!(matches!(
            r.set_field("Windows 11 24H2", "build", "23H2"),
            Err(ReleasesError::Duplicate(_))
        ));
        assert!(r.get("Windows 11 24H2").is_some());
    }
}
