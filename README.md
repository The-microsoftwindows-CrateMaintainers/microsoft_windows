# microsoft_windows
<img width="3072" height="2048" alt="image" src="https://github.com/user-attachments/assets/d74f96d0-5469-4030-9d07-462b7cf66ec6" />
`microsoft_windows` is a small Rust library for modeling Microsoft Windows
release metadata. It keeps each release's name, build label, NT version,
internal build number, and year together in a validated record. You can group
those records in memory, too. The crate doesn't inspect the computer it's
running on or come with a built-in list of releases.

## features

- represent a release by its name, build label, NT version, internal build
  number, and year
- validate values when creating or updating a record
- derive a display label from the release name and build label
- collect releases without silently replacing duplicate labels
- safely update a collection's key when a release's name or build changes

## use as a dependency

Add the repository to your application's `Cargo.toml`:

```toml
[dependencies]
microsoft_windows = { git = "https://github.com/vanna2017code/microsoft_windows" }
```

## quick start

```rust
use microsoft_windows::{MicrosoftWindows, Releases, Version};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let windows_11 = MicrosoftWindows::release(
        "Windows 11",
        "23H2",
        Version::new(10, 0)?,
        22631,
        2023,
    )?;

    println!("{} ({})", windows_11.label(), windows_11.internal_verstring());

    let mut releases = Releases::new();
    releases.insert(windows_11)?;

    if let Some(release) = releases.get("Windows 11 23H2") {
        println!("release year: {}", release.get_field("year")?);
    }

    Ok(())
}
```

## release records

Create records with `MicrosoftWindows::release`. Its fields are private, so
callers can't bypass validation by assigning values directly.

```rust
use microsoft_windows::{MicrosoftWindows, Version};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let windows_8_1_update_1 =
        MicrosoftWindows::release("Windows 8.1", "Update 1", Version::new(6, 3)?, 9600, 2014)?;
    println!("{}", windows_8_1_update_1.label());
    Ok(())
}
```

`Version` stores its major and minor parts separately. That keeps `6.1`
distinct from `6.10`, unlike a floating-point representation. Create one with
`Version::new(major, minor)` or parse a string such as `"10.0"`. A bare major
version such as `"10"` is read as `"10.0"`.

`MicrosoftWindows` provides these methods:

| method | description |
| --- | --- |
| `release(name, build, internal_version, internal_build, year)` | validate and create a release |
| `label()` | return the name and build together, such as `Windows 11 23H2` |
| `internal_verstring()` | return the NT version and internal build, such as `10.0.22631` |
| `get_field(field)` | read a supported field as text |
| `set_field(field, value)` | validate and update a supported field |

`get_field` and `set_field` use these field names:

| field | value accepted by `set_field` |
| --- | --- |
| `name` | non-empty text |
| `build` | non-empty text |
| `internal_version` | version text, such as `"10.0"`, or a floating-point value |
| `internal_build` | non-zero `u128` that fits in `u32` |
| `year` | non-zero `u128` that fits in `u16` |
| `internal_verstring` | read-only value derived from the version and build |

Text values for `name` and `build` are trimmed; blank values are rejected.
`Version` rejects `0.0`. For `internal_version`, use text if the minor part
matters: Rust represents the floating-point value `6.10` as `6.1`.

Invalid assignments return `FieldSetError` and leave the record unchanged.
An unsupported field name passed to `get_field` returns `FieldGetError`.

## working with a collection

`Releases` stores records under their derived `label()`:

```rust
use microsoft_windows::{MicrosoftWindows, Releases, Version};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let release =
        MicrosoftWindows::release("Windows 11", "23H2", Version::new(10, 0)?, 22631, 2023)?;
    let mut releases = Releases::new();
    releases.insert(release)?;

    if let Some(release) = releases.get("Windows 11 23H2") {
        println!("release year: {}", release.get_field("year")?);
    }
    Ok(())
}
```

The collection also provides `remove`, `len`, `is_empty`, and `iter`.
Inserting a label that's already present returns `ReleasesError::Duplicate`.
Use `Releases::set_field` to edit a stored record. If its name or build changes,
the collection updates the key. If the edit is invalid or the new label is
already in use, the operation returns an error and leaves the collection as it
was.

## build and test

Run the test suite from the repository root:

```sh
cargo test
```

## scope

This crate provides release data types and in-memory operations. It doesn't
query Windows, deserialize operating-system data, or include a comprehensive
release database. Collection iteration order isn't chronological or otherwise
guaranteed.

## what each function does

The following sections cover the public functions in the `MicrosoftWindows`
and `Releases` impl blocks. Each one has a short explanation followed by the
complete method implementation.

### `MicrosoftWindows::release`

This function is the main way to create a `MicrosoftWindows` value, and it gathers the five pieces of information that describe one release: its product name, build label, two-part NT version, internal build number, and release year. It returns a complete record rather than a partially initialized object, so callers have one clear place to provide all of the required release data. That also gives every caller the same validated starting point instead of relying on direct field assignment.
The name and build label are converted into `NonBlank` values, which trim surrounding whitespace and reject strings that are empty or contain only spaces. The version arrives as a `Version` value that has already passed its own constructor's validation, while the two numeric fields arrive using Rust's `u32` and `u16` types. Normalizing the strings keeps labels predictable and prevents empty names from becoming confusing collection keys.
Those integer types ensure that the internal build and year fit in their storage fields, but they still allow zero, so this method checks both values and rejects zero with `FieldSetError::SetValIsZeroOrBlank`. It also propagates any error returned while validating the name or build, instead of creating a record whose data is incomplete or misleading. This keeps the API's basic validity rules close to the place where records are created.
When every input is acceptable, the method returns `Ok` containing the initialized record, ready to inspect or insert into a `Releases` collection. If any validation fails, it returns an error immediately and no `MicrosoftWindows` value is produced, which keeps invalid data from entering the rest of the library. Callers can display the error or pass it upward without needing to undo a partially applied construction step.

```rust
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
```

**wrong use (does not compile):**

```rust
let release = MicrosoftWindows {
    name: NonBlank::new("Windows 11")?,
    build: NonBlank::new("23H2")?,
    internal_version: Version::new(10, 0)?,
    internal_build: 22631,
    year: 2023,
};
```

This tries to initialize the record by assigning its fields directly, but every field on `MicrosoftWindows` is private to the crate, so external code cannot construct the value this way. The compiler rejects the field access before it can create the record, and some values also have validated wrapper types rather than plain strings or integers. Use `release()` instead: it is public, checks the input, and keeps callers from bypassing the rules that prevent blank labels or zero-valued numbers.

### `MicrosoftWindows::internal_verstring`

This method combines the record's NT version and internal build number into the familiar three-part form used to identify a Windows build, placing the version first and the build number last. The result is a convenient text value for display, logging, or comparison when a caller wants to show the full internal version associated with a release. It saves callers from having to remember the formatting convention themselves.
For example, if the record stores an NT version of `10.0` and an internal build number of `22631`, this method returns the string `10.0.22631`. The `Version` type formats its own major and minor components, so the zero in `10.0` is preserved instead of being lost as it might be with an unsuitable numeric representation. This is useful in logs where the exact version spelling matters. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
The combined value is not stored as a separate field; the method formats it from the record's current version and build each time it is called. This design avoids keeping a cached string that could become stale if either component changes through `set_field` or through a collection update. The returned value therefore always corresponds to the values currently held by this record. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
Because the method only formats already validated values, it has no error return and cannot fail during normal use. Calling it does not modify the record, and repeated calls return the same string until the underlying version or internal build number has been changed. It is safe to use in display code because it performs no lookup, mutation, or fallible conversion. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn internal_verstring(&self) -> String {
    format!("{}.{}", self.internal_version, self.internal_build)
}
```

**wrong use (does not compile):**

```rust
let full_version = release.internal_verstring()?;
```

The `?` operator is only appropriate for expressions whose error can be returned from the current function, but `internal_verstring()` returns a plain `String`, not a `Result` or `Option`. As a result, Rust rejects the operator here instead of producing the version text. Call the method without `?` and use the returned string directly; keep `?` for genuinely fallible calls such as `Version::new(...)` or `get_field(...)`, which report errors in their return values.

### `MicrosoftWindows::label`

This method joins the human-readable release name and its build label with a single space to make one convenient identifier for the record. It uses both values because neither one alone is guaranteed to distinguish a release from another record in the collection. That gives callers a readable key that reflects the release's identity instead of an unrelated numeric index. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
For example, a record whose name is `Windows 11` and whose build label is `23H2` has the label `Windows 11 23H2`; another build of the same product can therefore have its own separate label. This makes examples and lookups easy to read while still distinguishing releases that share the same product name. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
The `Releases` collection uses this derived text as the key for insertion, lookup, removal, and safe updates, so callers can refer to a record without choosing an unrelated identifier. The label is calculated from the record instead of being independently stored, keeping it tied to its source fields. Callers should use the exact returned string when addressing a record in that collection. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
If either the name or build label changes, the value returned by `label()` changes as well, and a collection update moves the record to the matching new key. The method only constructs and returns a `String`; it does not edit the record or check whether another record already uses the same label. Duplicate checking belongs to `Releases::insert` and `Releases::set_field`. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn label(&self) -> String {
    format!("{} {}", self.name, self.build)
}
```

**wrong use:**

```rust
let old_label = release.label();
releases.set_field(&old_label, "build", "24H2")?;
let still_the_same = releases.get(&old_label);
```

This assumes that a label stays unchanged after its name or build field changes, but `label()` is deliberately derived from those two fields, so a successful update creates a new label. The final lookup therefore uses the stale key and returns `None`; the record is now stored under the updated label instead. Calculate the label again from the updated record, or use the known new label, whenever an update changes either part of its identity.

### `MicrosoftWindows::get_field`

This method lets a caller choose one supported field by its exact string name and receive the selected value as a `String`, even when the value is stored internally as a number or a special validated type. It is useful when a caller needs generic field access for displaying records, building a simple table, or forwarding the data to another part of an application. It avoids requiring separate access logic for each stored type.
The valid names are `name`, `build`, `internal_version`, `internal_build`, `internal_verstring`, and `year`; each must use the exact spelling shown, including the underscore where present. Values such as the year and internal build are converted to text, while the version uses its `Display` implementation to retain its major and minor parts. This consistent result type is convenient for generic output.
The `internal_verstring` option is included even though it is not stored directly in the record, because it is derived from the NT version and internal build number and is useful to read as one value. This method only borrows from the record, so selecting a field does not change or remove any stored information. It can therefore be used repeatedly while inspecting the same release. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
If the requested name is not supported, the method returns `FieldGetError::InvalidFieldAccess` instead of returning an empty string or silently guessing what the caller intended. The `Result` return type makes that failure explicit and lets calling code handle invalid field names. A caller can report the bad key or choose another supported field without altering the release. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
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
```

**wrong use:**

```rust
let product_name = release.get_field("product_name").unwrap();
```

`product_name` looks descriptive, but it is not one of the exact field names supported by this method; the valid key is `name`. The method returns `Err(FieldGetError::InvalidFieldAccess)` for an unknown key, and calling `unwrap()` on that error panics instead of giving the caller a useful value. Use one of the documented names and handle the `Result` with `?`, `match`, or another explicit error-handling pattern.

### `MicrosoftWindows::set_field`

This method updates one field on an existing record after matching the requested field name with a supported value type and validating the new contents. It accepts text for names and build labels, text or a floating-point value for the internal version, and integer values for the internal build number and year. The accepted type depends on the field being changed, not just on the value itself. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
Text supplied for a name or build is trimmed and rejected if it is blank, while version text is parsed into a `Version` so malformed numbers and the invalid `0.0` version cannot be stored. Integer values are checked for zero and range before they are converted into the narrower `u32` or `u16` field type. These checks happen before the new value is assigned. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
For internal versions, text is the safer choice whenever the minor component matters, because a floating-point input such as `6.10` has already become `6.1` before this method receives it. A float is still accepted for convenience, but the method cannot recover precision that the caller's floating-point representation has discarded. Passing text keeps the intended digits intact. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
If the field name is unknown, the value has the wrong type, or validation fails, the method returns a `FieldSetError` and leaves the original field unchanged. On success it returns `Ok(())`; this method changes only the selected field and does not update any surrounding `Releases` collection key. Use the collection's own `set_field` method when that key also needs to follow the edit. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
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
```

**wrong use:**

```rust
release.set_field("year", "2024")?;
```

The text `"2024"` may look like a number to a person, but this method does not parse numeric strings for the `year` field; it accepts an integer value represented as `u128`. The call therefore returns `FieldSetError::InvalidFieldSet`, and the record's year remains unchanged. Pass `2024u128` instead, which gives the method the value type it expects and lets it check the range before storing it. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::new`

This method creates a fresh `Releases` collection whose internal `HashMap` contains no records and is ready to accept the first release. It gives the caller a clear, descriptive way to begin managing records without needing to know how the collection stores its data internally. The representation can change without changing this constructor's interface. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
The method returns the same empty state as the type's `Default` implementation, so using `Releases::new()` is a convenient choice when the code is explicitly starting a new collection. It takes no arguments because there are no initial records or configuration values to provide. Both forms give callers an independent collection. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
After construction, callers can use `insert` to add releases, `get` to find them by their full labels, and `remove` to take them out again. The collection can also be inspected with `len`, `is_empty`, and `iter` without accessing the internal map directly. These methods provide the ordinary operations needed for an in-memory set of records. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
Since creating an empty map does not involve validating user data or performing fallible work, this function returns a `Releases` value directly rather than wrapping it in a `Result`. It also makes no changes to any other collection or record. The returned value can be moved into another function or kept locally by the caller. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn new() -> Self {
    Self::default()
}
```

**wrong use (does not compile):**

```rust
let releases = Releases::new(vec![release]);
```

`Releases::new()` takes no arguments and always creates an empty collection, so Rust reports an argument-count error for this call. The constructor does not accept an initial list or silently populate itself from another collection; that keeps creation simple and explicit. Create the empty value first, then pass each record to `insert`, where duplicate labels can be checked and reported. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::insert`

This method adds a release by calculating its current `label()` and using that text as the key in the collection's internal map. The caller transfers ownership of the record to the collection, so after a successful insert the collection is responsible for keeping and returning that value. This makes insertion an explicit ownership handoff rather than an implicit copy. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
If the derived label is not already present, the map entry is vacant, the record is inserted, and the method returns `Ok(())` to show that the operation succeeded. This behavior lets callers build a collection incrementally while keeping the key consistent with the record's name and build label. The label is derived automatically, so callers cannot accidentally supply a mismatched key. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
If another release already has the same label, the occupied map entry is detected before anything is replaced, and the method returns `ReleasesError::Duplicate` containing the conflicting label. The collection is left as it was, so an accidental duplicate cannot silently overwrite a previously stored record. The error makes the conflict available to the caller for display or handling. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
The duplicate check is based on the complete label, not just the NT version or internal build number, because distinct products or build labels may share those numeric values. Callers can inspect the error and decide whether to choose another label or keep the existing record. This check is what lets the collection reject collisions consistently. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn insert(&mut self, release: MicrosoftWindows) -> Result<(), ReleasesError> {
    match self.map.entry(release.label()) {
        Entry::Vacant(e) => {
            e.insert(release);
            Ok(())
        }
        Entry::Occupied(e) => Err(ReleasesError::Duplicate(e.key().clone())),
    }
}
```

**wrong use:**

```rust
releases.insert(first_release).unwrap();
releases.insert(another_release_with_the_same_label).unwrap();
```

The second call returns `Err(ReleasesError::Duplicate(...))` because both records produce the same label, so `unwrap()` turns an expected duplicate case into a panic. `insert` intentionally refuses to overwrite an existing record, which protects stored data from being silently replaced. Handle the returned `Result` and decide whether to report the duplicate, keep the original value, or choose a different label.

### `Releases::get`

This method searches the collection for an exact match to the full release label supplied by the caller, such as `Windows 11 23H2`. It does not search by product name alone, internal version, year, or a partial label, so the lookup key should come from `label()` or match the stored label precisely. Matching is literal rather than fuzzy. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
When the key exists, the method returns `Some` containing a shared reference to the stored `MicrosoftWindows` value, allowing the caller to read it without taking ownership away from the collection. That borrowed reference avoids copying the full record and keeps the collection's stored value in place. The caller can inspect its label or fields while the borrow remains valid. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
When no entry has that key, it returns `None`, which calling code can handle using `if let`, `match`, `unwrap_or`, or other standard `Option` operations. The method does not invent a fallback record or return an error for an ordinary missing lookup. This keeps absence distinct from an invalid field or failed update. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
Because the receiver is borrowed immutably, this lookup cannot insert, remove, or update entries. It is intended for inspection; use `set_field` to edit a stored record or `remove` when the caller needs to take a record out of the collection. The lookup itself has no side effects. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn get(&self, label: &str) -> Option<&MicrosoftWindows> {
    self.map.get(label)
}
```

**wrong use:**

```rust
let release = releases.get("Windows 11");
```

This supplies only the product name, but `get` performs an exact lookup using the complete label, which includes both the name and build, such as `Windows 11 23H2`. Since `"Windows 11"` is not the stored key, the method returns `None` even when Windows 11 records exist. Use the full label returned by `release.label()` or construct the exact name-and-build string that was inserted. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::remove`

This method removes the record whose full label exactly matches the supplied key, using the same label format that `label()` returns for a release. A successful removal takes the entry out of the internal map, so later calls to `get` with that label will no longer find it. The operation targets only one exact key. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
When a matching entry exists, the method returns `Some` containing the owned `MicrosoftWindows` value rather than a borrowed reference. The caller can keep that value, inspect it, change it, or insert it into another collection without cloning it first. Ownership is transferred back to the caller as part of the removal result. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
When no entry has the requested label, the method returns `None` and does not disturb any of the other stored releases. This makes a missing key an ordinary result that callers can handle without treating it as an exceptional failure. No error is raised just because the requested record is absent. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
Removal does not validate or rewrite the record because it is no longer part of this collection after the operation completes. If the caller later inserts the returned value again, its current name and build are used to derive the key for the new entry. Any edits made while it is outside the collection therefore affect its next label. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn remove(&mut self, label: &str) -> Option<MicrosoftWindows> {
    self.map.remove(label)
}
```

**wrong use:**

```rust
let removed = releases.remove("Windows 11");
```

This has the same exact-key issue as `get`: the collection key includes the build label, so `"Windows 11"` alone does not identify a stored entry. The call returns `None` and removes nothing, even if one or more Windows 11 releases are present. Pass the full label, such as `Windows 11 23H2`, and check the returned `Option` to confirm whether a record was actually removed. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::len`

This method returns the current number of entries in the collection as a `usize`, Rust's standard type for representing the size of a collection. Each entry corresponds to one stored label and one `MicrosoftWindows` record, so the result counts records rather than versions, years, or product names. It is the collection's current item count. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
Two releases can share an NT version or year and still count as two entries when they have different labels, while duplicate labels cannot both be present because `insert` rejects them. This makes `len()` a simple count of records currently managed by this particular `Releases` value. It does not inspect the record contents. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
The method only reads the map and returns its entry count; it does not change any record, key, or iteration state. It is useful when displaying totals, reserving space elsewhere, or checking how many records remain after insertions and removals. Repeated calls return the same answer unless another operation changes the collection. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
An empty collection returns zero, and every successful `insert` increases the count by one while every successful `remove` decreases it by one. A rejected duplicate insertion and a removal of a missing label do not change the count. The count therefore reflects successful changes only. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn len(&self) -> usize {
    self.map.len()
}
```

**wrong use:**

```rust
let latest_release_year = releases.len() as u16;
```

`len()` counts how many records are in the collection; it does not return a year, build number, or version, so converting that count to `u16` does not produce meaningful release metadata. For example, a collection containing five releases has a length of five regardless of whether those releases came from 2009, 2022, or another year. Read the `year` field from a specific record with `get_field("year")` instead.

### `Releases::is_empty`

This method gives a direct yes-or-no answer about whether the collection currently contains any release records. It returns `true` when the map has no entries, including immediately after `Releases::new()` or after every record has been removed. It does not need a label or record to perform the check. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
It returns `false` as soon as at least one record has been inserted, no matter which product name, build label, version, or year that record contains. The result describes only the current state of this collection and does not depend on any other data. One stored release is enough to make the answer false. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
Use `is_empty()` when the code only needs to decide whether there is anything to process, display, or iterate over, rather than needing the exact count returned by `len()`. This makes the intent clearer than comparing a count against zero. It is a useful guard before loops that would otherwise do no work. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
The method borrows the collection without modifying it, so it can be called before or after a lookup and will not consume records. Its answer changes only when an operation such as a successful `insert` or `remove` changes the number of stored entries. A failed operation does not change the empty/non-empty state. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn is_empty(&self) -> bool {
    self.map.is_empty()
}
```

**wrong use:**

```rust
if releases.is_empty() {
    print_all_releases(&releases);
}
```

This puts the work in the opposite branch from the one its name suggests: `is_empty()` returns `true` only when there are no records to print. The body would therefore run for an empty collection and skip the releases when the collection contains data. Use `if !releases.is_empty()` before processing, or iterate directly and let the loop handle an empty collection naturally. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::iter`

This method returns an iterator whose items pair each stored label with a shared reference to its corresponding `MicrosoftWindows` record. The item type exposes enough information to inspect both the lookup key and its record while leaving the collection's ownership and internal map private. Each item represents one map entry. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
Because the iterator borrows from the collection, it does not clone the `String` keys or release values and does not remove any entries as it walks through them. Callers can use it in a `for` loop to print, filter, or examine all of the records currently stored. This keeps traversal efficient for larger collections. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
The iterator is useful when a caller needs the whole collection rather than one record found by `get`, and it works with ordinary Rust iterator operations. The references remain tied to the borrow of `Releases`, so the collection cannot be mutably changed while those borrowed items are still in use. This follows Rust's usual borrowing rules. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
The underlying storage is a `HashMap`, which does not promise a stable or chronological iteration order; two passes may yield records in different orders. If an application needs ordering by year or another field, it should sort the collected references or values explicitly. Iteration alone never implies a historical timeline. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
pub fn iter(&self) -> impl Iterator<Item = (&String, &MicrosoftWindows)> {
    self.map.iter()
}
```

**wrong use:**

```rust
let oldest_release = releases.iter().next();
```

This treats the first item yielded by `iter()` as the oldest release, but the underlying storage is a `HashMap` and does not provide chronological ordering. The first item may differ between runs or after map changes, so it cannot reliably identify the earliest year or build. Collect and sort the items by the field you care about before selecting the first or last element. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.

### `Releases::set_field`

This method finds a record by its current full label and applies the same field-name, type, and value validation used by `MicrosoftWindows::set_field`. It temporarily removes the record from the map so the method can safely determine whether a changed name or build requires a different collection key. The caller supplies the old label to identify which record should change. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
After a valid field update, it derives the record's new label; if that label is different and already belongs to another record, the operation is rejected with `ReleasesError::Duplicate`. If the label is free, the modified record is inserted under that new key so future lookups use the record's current identity. No stale key is left behind after a successful rename. Keeping the operation explicit makes the library easier to compose: callers can handle its documented return type, choose a separate method for other work, and avoid depending on fallback behavior, conversions, or side effects that this API does not promise.
If the requested original label does not exist, the method returns `ReleasesError::NotFound`; if the field update itself is invalid, the underlying field error is wrapped in `ReleasesError::Field`. In either situation, the record is not silently discarded or left under an inconsistent key. Duplicate errors also identify the key that prevented the update. The practical rule is to follow the exact contract described here rather than infer extra behavior from the method name: provide complete data, check the returned value, and handle ordinary errors or absent entries deliberately.
Before attempting the update, the method saves a clone of the original record, and it restores that record under the original label whenever validation or duplicate checking fails. This rollback behavior means callers can treat the operation as all-or-nothing even when changing a key field. The collection stays valid after either success or failure. This also matters when several releases are managed together, because the same predictable rule applies to every record and prevents results from depending on hidden defaults, accidental ordering, or values belonging to a different release.

```rust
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
```

**wrong use:**

```rust
releases.set_field("Windows 11 22H2", "build", "23H2")?;
releases.set_field("Windows 11 22H2", "year", 2024u128)?;
```

After the first call succeeds, the record is re-keyed from `Windows 11 22H2` to `Windows 11 23H2`, so the second call cannot find the old label and returns `ReleasesError::NotFound`. The update does not keep aliases for previous labels. Use the new label for later updates, or save the returned identity by reading `label()` from the updated record when you next access it. This distinction is useful in application code because it tells callers which result to trust, what kind of input to prepare, and whether a missing value or validation error needs attention; the method does not silently guess at a different intent.
