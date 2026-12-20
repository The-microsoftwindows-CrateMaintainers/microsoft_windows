# microsoft_windows: a simple implementation of Windows releases

Hello there! Thank you for finding our `microsoft_windows` crate. This guide will explore and explain the different functions, types and uses of our library. You will also find some good information about contributing, helping and reporting issues.

## Main use

`microsoft_windows` is a library crate designed purely for simulating Microsoft Windows releases. This could be great if, for example, your program needs to deserialize data from your OS into a Rust struct (coming soon). Another case is when you have a list of structs representing Windows releases and you want a table with identification keys, so you can check something against the table or put the releases in chronological order (also coming soon).

## Functions, types and uses

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicrosoftWindows {
    name: NonBlank,
    build: NonBlank,
    internal_version: Version,
    internal_build: NonZeroU32,
    year: NonZeroU16,
}
```

This public struct, which means it is exposed to the public API, is the structural data type that represents, well, Microsoft Windows releases. You might expect to build one like this:

```rust
// does not compile for several reasons
let windows_7_rtm = MicrosoftWindows {
    name: "Windows 7",
    build: "RTM",
    internal_version: Version::new(6, 1),
    internal_build: 7600,
    year: 2009,
};
```

This is invalid code because the struct is public but its fields are private (and their types are not plain strings and numbers). there are other causes, but those are not related to our discussion (if you want them, here: their types are not plain strings and numbers). You have to use the `release()` associated function to create the value. It is called a constructor, because it builds the struct, but in Rust it isn't a constructor: it's just an associated function.

```rust
use microsoft_windows::{MicrosoftWindows, Version};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let windows_8_dot_1_upd1 =
        MicrosoftWindows::release("Windows 8.1", "Update 1", Version::new(6, 3)?, 9600, 2014)?;
    println!("{}", windows_8_dot_1_upd1.label());
    Ok(())
}
```

make sure to use this variable (or any other variable that you create.) or else, Rust will complain:
```plain_text
Compiling microsoft_windows v0.1.0 (D:\microsoft_windows)
warning: unused variable: `windows_8_dot_1_upd1`
 --> src\main.rs:5:9
  |
5 |     let windows_8_dot_1_upd1 =
  |         ^^^^^^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_windows_8_dot_1_upd1`
  |
  = note: `#[warn(unused_variables)]` on by default

warning: `microsoft_windows` (bin "microsoft_windows") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.52s
```
even though it's a warning, it's good to heed all warnings.

### have you been wondering?
you can guess the topic by the title: it's something that you've been wondering. and i think i know what's you're wondering: what's the ```.label()``` thing? well, it's a method, and we'll show you the implementor block (impl) for the entire struct:
```rust
impl MicrosoftWindows {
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
    pub fn internal_verstring(&self) -> String {
        format!("{}.{}", self.internal_version, self.internal_build)
    }

    /// The identity of a release, e.g. "Windows 7 SP1" or "Windows 7 6000".
    /// No single field is unique (Windows 10 and 11 share 10.0, service packs
    /// share their base build number), so the key is built from name + build.
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.build)
    }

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
#[derive(Debug, Default)]
pub struct Releases {
    map: HashMap<String, MicrosoftWindows>,
}

impl Releases {
    pub fn new() -> Self {
        Self::default()
    }

    /// Rejects duplicates instead of silently overwriting.
    pub fn insert(&mut self, release: MicrosoftWindows) -> Result<(), ReleasesError> {
        match self.map.entry(release.label()) {
            Entry::Vacant(e) => {
                e.insert(release);
                Ok(())
            }
            Entry::Occupied(e) => Err(ReleasesError::Duplicate(e.key().clone())),
        }
    }

    pub fn get(&self, label: &str) -> Option<&MicrosoftWindows> {
        self.map.get(label)
    }

    pub fn remove(&mut self, label: &str) -> Option<MicrosoftWindows> {
        self.map.remove(label)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &MicrosoftWindows)> {
        self.map.iter()
    }

    /// Edit a release by label. If the edit changes `name` or `build`, the
    /// entry is re-keyed. On any error, the collection is left unchanged.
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
```