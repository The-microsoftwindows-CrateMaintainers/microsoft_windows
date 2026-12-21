//! In-memory data model and collection for Microsoft Windows release metadata.
//!
//! `microsoft_windows` validates names, build labels, NT versions, internal
//! build numbers, and release years. It does not query or modify Windows.
//! Future features may read system data, but official functions are not
//! permitted to send data to servers or modify, add, or delete system
//! components.
//!
//! See the [README](https://github.com/vanna2017code/microsoft_windows/blob/main/README.md)
//! for examples and API details. See [the don't-worry guide](https://github.com/vanna2017code/microsoft_windows/blob/main/dont-worry.md)
//! for the project's current data, network, and system behavior.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt;
use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// An error returned while reading a field from a release.
#[derive(Debug, thiserror::Error)]
pub enum FieldGetError {
    #[error("CRITICAL ERROR: Invalid field")]
    InvalidFieldAccess,
}

/// An error returned while validating or assigning a release field.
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

/// A string that is never empty or whitespace-only. Stored trimmed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NonBlank(String);

impl NonBlank {
    /// Creates a trimmed, whitespace-validated string.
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
}

impl Version {
    /// Creates a version whose major and minor components are both preserved.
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
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let (maj, min) = s.split_once('.').unwrap_or((s, "0"));
        let major = maj.parse().map_err(|_| FieldSetError::InvalidValue)?;
        let minor = min.parse().map_err(|_| FieldSetError::InvalidValue)?;
        Self::new(major, minor)
    }
}

impl fmt::Display for Version {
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
    pub fn internal_verstring(&self) -> String {
        format!("{}.{}", self.internal_version, self.internal_build)
    }

    /// The identity of a release, e.g. "Windows 7 SP1" or "Windows 7 6000".
    /// No single field is unique (Windows 10 and 11 share 10.0, service packs
    /// share their base build number), so the key is built from name + build.
    /// Returns the release name and build label joined as one display label.
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.build)
    }

    /// Reads a supported field by name and returns it as text.
    ///
    /// Supported names are `name`, `build`, `internal_version`,
    /// `internal_build`, `internal_verstring`, and `year`.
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
#[derive(Debug, Default)]
pub struct Releases {
    map: HashMap<String, MicrosoftWindows>,
}

impl Releases {
    /// Creates an empty release collection.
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
