# microsoft_windows: no system changes

## what this crate does

`microsoft_windows` is a Rust library for describing Windows release metadata, such as product names, build labels, NT versions, internal build numbers, and release years, as records that a program can create, inspect, and manage in memory.
Its main purpose is to represent data supplied by the program, not to simulate a running Windows installation or reproduce every operating-system feature, so the library stays focused on release records rather than device control or system management.
A release record can include a human-readable name, a build label, a major-and-minor NT version, an internal build number, and a year; keeping these values together helps applications describe releases consistently.
The `Version` type stores major and minor components separately, preserving distinctions such as `6.1` and `6.10` that could be confusing if represented as ordinary decimal numbers.
The crate gives Rust programs a small, structured way to work with these details, without implying that it detects, configures, repairs, or otherwise controls the Windows computer where the program runs.

The public types let a program create a release record, read its fields, update valid values, and group several records in a `Releases` collection with labels derived from their names and builds.
The collection can add entries, find an entry by its full label, remove an entry, report how many entries it contains, and provide an iterator for inspecting the records currently stored there.
When records are created or updated, the library checks values such as blank labels, zero build numbers, invalid versions, and numbers that exceed the field's supported range, returning errors for rejected inputs.
These checks help keep the program's own release data consistent. They validate supplied values but are not themselves a claim that the crate cannot add system-data-reading features in the future.
The application using the crate decides which records to create and what to do with them, while the crate provides types and operations for handling those records safely in Rust.

## what this crate does and does not change

Future features may read system data, inspect operating-system information, or call Windows APIs when a release is explicitly designed to provide that capability.
That future possibility does not give any official function permission to send data to servers or to modify, add, or delete files and other system components.
The current crate does not attempt to simulate the behavior of the Windows desktop, launch programs, change configuration, manage accounts, or perform maintenance on the operating system.
A record with the name `Windows 11` is only data created by the calling program; it is not proof that Windows 11 is installed on the current computer.
The crate models details about release names and versions, so its purpose is different from system-inspection utilities, device-management libraries, and tools that make changes to Windows.

The current functions do not install Windows, download updates, change boot settings, edit the registry, create or remove system files, or silently apply release information to the host computer.
Future functions may add system-data-reading access, but the promise is that no official function, old or new, will send data to servers or modify, add, or delete files and system components.
Calling `set_field` changes a field on an in-memory record, while calling `Releases::remove` removes a record from an in-memory collection, and neither operation targets files on disk.
The word “simulate” in the project's description refers to representing Windows release metadata in application data, not running a virtual operating system or changing an actual Windows installation.
These statements describe the `microsoft_windows` crate itself; another application that depends on it may perform unrelated operations through its own code or other dependencies.

## where the data lives

The `Releases` collection stores records in a Rust `HashMap` owned by the collection, which means the entries exist as ordinary data in the running program's memory.
Creating a record or adding it to a collection does not automatically write it to a file, registry key, database, network service, or any other persistent storage location.
Reading a field returns a value to the calling program, and editing a field changes the Rust record that the program is currently holding in memory.
Removing a release deletes that entry from the collection's map and returns the record to the caller, but it does not delete information from Windows or from the computer's disk.
The collection's iterator exposes references to its records for inspection, and it does not save, export, synchronize, or otherwise persist those values on its own.

As with other ordinary Rust values, the records remain available while the program keeps them and are released when the program drops them or terminates, unless the application separately saves them.
If a developer chooses to serialize, write, upload, or otherwise preserve data using additional application code, that behavior belongs to that code and is not performed automatically by this crate.
The library currently provides no built-in release database, file loader, file writer, operating-system query, or background synchronization service that could store or retrieve release records independently.
A caller can create its own record values, pass them to `Releases::insert`, and later read or remove them; these operations apply only to the collection instance used by that program.
This makes the crate a data model and in-memory collection rather than a persistent store, and the calling application remains responsible for any storage it intentionally adds.

## no sending or modification

I cannot promise that future features will never read system data, but I can guarantee that no current or future function in the official releases will send data to servers or modify, add, or delete files or other system components.

The crate's implementation uses Rust data structures, formatting, numeric types, string parsing, and error definitions to validate and manage release records in memory.
Current code does not open files or communicate with remote servers as part of these operations, and future system-reading features will remain separate from sending or modification behavior.
The `thiserror` dependency defines error types; it does not by itself add networking or file-management behavior to the release-record methods.
The examples construct records directly from values written in the program, while future examples may demonstrate system-data-reading features without changing or transmitting that data.
Official functions may be expanded to accept or read more information, but none will send it to servers or use it to alter, add, or delete files or system components.

There is no background worker in the crate that continues running after a method returns, watches the computer for changes, downloads release information, or periodically modifies records.
The current collection does not synchronize with online services or modify files, and iterating through it reads the in-memory labels and records it already contains.
A future system-reading function may need access or permission, but an application may separately choose to send or change data through code outside this crate; those actions are not official `microsoft_windows` functions.
No credentials or network connection are needed for current in-memory functions, and future system-reading functions could require permission depending on what the platform exposes.
If you want to check exactly what a published version does, inspect that version's source and dependency list as well as the surrounding application that uses it.

## you stay in control

Your program supplies the release names, build labels, versions, internal build numbers, and years that it wants to represent; the crate does not choose or discover those values for you.
The `MicrosoftWindows::release` function validates the values provided by the caller, and the collection methods act on the records that the caller explicitly inserts into that collection.
You can decide whether to create one record, manage several records, update an existing entry, remove an entry, or simply leave the collection empty.
When an input is invalid, the library returns a typed error so that the calling program can display a message, reject the data, or choose another response.
That design leaves decisions about sources, storage, display, and application behavior with the developer rather than performing unexpected work behind the scenes.

The library does not automatically discover all Windows releases, so an application should not treat an empty collection as evidence about which Windows versions exist or are installed.
A release record describes only the values supplied when it was created or the values later accepted through a field update; it is not an authoritative system report.
If your program includes other crates or performs additional tasks, review those components separately, because this crate's limited behavior does not describe the behavior of the entire application.
You can review the crate's source code to see how its functions validate inputs, derive labels, and manage records, and you can run its tests when working with the project.
For ordinary use, think of `microsoft_windows` as a small library for organizing release information, not as software that administers or changes a computer.

## in short

`microsoft_windows` represents release details as Rust values, and its collection methods let a program store, find, update, inspect, and remove those values while the program is running.
The crate's current implementation represents supplied release data and does not use system discovery to make decisions about what release data a program should contain.
Future functions may be able to read system data, but no official function, old or new, will send that data to servers or modify, add, or delete system files and components.
Changes made through the API affect the record or collection in memory, and they remain separate from Windows configuration and the files stored on the computer.
The library's role is to help application developers model release metadata, while the application and its developer remain responsible for any other behavior they add.

This note is about the behavior of official `microsoft_windows` releases and should not be read as a guarantee about every program that uses it or every third-party fork.
A program can combine this library with other code that reads files, makes network requests, or interacts with Windows, so review the complete application when assessing its behavior.
The crate's names and examples refer to Windows releases as data; they do not mean the library changes the real operating system or simulates a complete desktop environment.
If you only use the documented record and collection functions, their purpose is to work with the values you provide and return results within your Rust program.
In short, this crate is for modeling and organizing Windows release metadata. Official versions may later gain system-data-reading features, but they will not send data to servers or modify, add, or delete system files and components.

## any problems?
If you start to see network activity, unexpected system changes, or a missing or modified file, do not assume the official `microsoft_windows` crate is responsible. Check the rest of the application, its dependencies, and the package version you actually installed. Official functions are not permitted to send data or modify, add, or delete system components, so unexpected behavior is evidence that something outside the official promise may be involved.

Future official features may be able to read system data, but that reading capability is not permission to transmit data or change files and components. If an official source or published release appears to contain sending or modification code, compare it with the repository and report the discrepancy rather than assuming the behavior is intended.

Other people can copy the public source and publish modified forks or look-alike packages marketed as "full" or "mega" versions. The source remains public on GitHub, but a third-party package is not the official crate and is not covered by the same promise. A malicious fork might try to steal data or modify core OS components such as:
- Boot and startup components
- Core system files and shared libraries
- Device drivers
- System configuration and registry data
- Security and recovery components
- User files

Unofficial WhatsApp modifications are a real-world example of software marketed for extra features while being found to contain malware. This is a warning about untrusted forks and modified distributions, not a claim that the official `microsoft_windows` crate will send data or make system changes.
