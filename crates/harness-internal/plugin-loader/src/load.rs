//! Listing and opening Plugin libraries, owning a loaded Plugin, and
//! naming why one did not load.

use std::env::consts::DLL_EXTENSION;
use std::ffi::{OsStr, c_void};
use std::io;
use std::path::{Path, PathBuf};

use runvil_plugin::{Error, ErrorCode, ErrorFact};
use runvil_plugin_sys::PluginEntry;

use crate::host::send_unload;
use crate::session::Session;

#[cfg(test)]
#[path = "load-tests.rs"]
mod tests;

/// One library-extension entry found in a Plugin directory.
pub(crate) enum ListedEntry {
    /// A regular file (or symlink to one) ready to open.
    File(PathBuf),
    /// An entry whose metadata could not be read; recorded as a per-file
    /// open failure without stopping sibling libraries.
    Failed { path: PathBuf, cause: io::Error },
}

#[cfg(test)]
impl ListedEntry {
    fn path(&self) -> &Path {
        match self {
            ListedEntry::File(path) | ListedEntry::Failed { path, .. } => path,
        }
    }
}

/// The top-level regular files in `directory` whose extension is
/// `std::env::consts::DLL_EXTENSION`, sorted by file name, each made
/// absolute with `std::path::absolute`. Other files and subdirectories are
/// ignored, and the extension is compared exactly. A symbolic link to a
/// regular file counts as that file, and a link that leads nowhere is
/// ignored. An entry whose metadata fails with another error is returned as
/// [`ListedEntry::Failed`] so sibling libraries still load.
///
/// # Errors
/// Returns a universal `PluginLoadFailed` error (`Reason = "directory"`,
/// `Path = directory`) when `directory` itself cannot be resolved or read.
pub(crate) fn plugin_files(directory: &Path) -> Result<Vec<ListedEntry>, Error> {
    // A closure, because `std::fs::metadata` as a function item is generic
    // over its argument and is not `Fn(&Path)` for every lifetime.
    list_plugin_files(directory, |path| std::fs::metadata(path))
}

/// The body of [`plugin_files`], with the metadata read passed in. A test
/// needs that seam: `std::fs::Metadata` cannot be constructed, and a real
/// entry whose metadata fails needs a symbolic link loop that only Unix can
/// make cheaply.
fn list_plugin_files(
    directory: &Path,
    metadata: impl Fn(&Path) -> io::Result<std::fs::Metadata>,
) -> Result<Vec<ListedEntry>, Error> {
    let dir_err = |cause: io::Error| {
        let mut error = make_load_error("directory", "the Plugin directory could not be read")
            .with_cause(&cause);
        error
            .facts
            .insert(ErrorFact::Path, directory.display().to_string().into());
        error
    };
    let abs_dir = std::path::absolute(directory).map_err(dir_err)?;
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(&abs_dir).map_err(dir_err)? {
        let entry = entry.map_err(dir_err)?;
        let path = entry.path();
        if path.extension() != Some(OsStr::new(DLL_EXTENSION)) {
            continue;
        }
        // `metadata` follows a link.
        let listed = match is_regular_file(metadata(&path)) {
            Ok(true) => ListedEntry::File(abs_dir.join(entry.file_name())),
            Ok(false) => continue,
            Err(cause) => ListedEntry::Failed {
                path: abs_dir.join(entry.file_name()),
                cause,
            },
        };
        entries.push((entry.file_name(), listed));
    }
    entries.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(entries.into_iter().map(|(_, entry)| entry).collect())
}

/// Whether `metadata`, read for an entry the directory listing returned,
/// is a regular file. A `NotFound` error means the entry is not one: a
/// link that leads nowhere, or an entry removed since the listing. Any
/// other error, such as a permission error, is returned, so the entry
/// does not silently vanish from the Plugin directory's report.
fn is_regular_file(metadata: io::Result<std::fs::Metadata>) -> io::Result<bool> {
    match metadata {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// The one symbol a library Plugin exports.
const ENTRY_POINT: &[u8] = b"runvil_plugin\0";

/// Opens the library at the absolute `path`. On Windows its own
/// dependencies resolve only from its directory and System32, with
/// `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32`.
#[cfg(target_os = "windows")]
fn open_library(path: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::windows::{LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32};

    let flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
    // SAFETY: the path is absolute, as LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR
    // requires. Opening a library runs its initialization code, which the
    // contract in `insert_plugin_dir`'s documentation covers, and its
    // dependencies resolve only beside it or from System32.
    let library = unsafe { libloading::os::windows::Library::load_with_flags(path, flags) }?;
    Ok(library.into())
}

/// Opens the library at `path`.
#[cfg(not(target_os = "windows"))]
fn open_library(path: &Path) -> Result<libloading::Library, libloading::Error> {
    // SAFETY: opening a library runs its initialization code, which the
    // contract in `insert_plugin_dir`'s documentation covers.
    unsafe { libloading::Library::new(path) }
}

/// Opens the library at `path` and resolves `ENTRY_POINT`. The entry point
/// is valid only while the returned library stays open. When the symbol is
/// missing, the library closes before this returns.
pub(crate) fn open_entry(path: &Path) -> Result<(libloading::Library, PluginEntry), Error> {
    let library = open_library(path).map_err(|error| {
        make_load_error("open", "the library could not be opened").with_cause(&error)
    })?;
    let entry = {
        // SAFETY: the C contract gives `runvil_plugin` the shape of
        // `PluginEntry`, and `ENTRY_POINT` ends in NUL.
        let symbol = unsafe { library.get::<PluginEntry>(ENTRY_POINT) }.map_err(|error| {
            make_load_error("missing_entry", "runvil_plugin is missing").with_cause(&error)
        })?;
        *symbol
    };
    Ok((library, entry))
}

/// A live Plugin instance: the entry point, the pointer RV_PLUGIN_LOAD set,
/// and the session that load's `ctx` points at. Dropping it sends
/// RV_PLUGIN_UNLOAD once, and fields drop after `Drop::drop`, so the `ctx`
/// is freed only after RV_PLUGIN_UNLOAD returns. So while a Plugin is
/// loaded, its load's `ctx` is the address of no other call's.
pub(crate) struct Instance {
    entry: PluginEntry,
    plugin: *mut c_void,
    _ctx: Box<Session>,
}

impl Instance {
    /// Takes ownership of the instance `plugin` that a successful
    /// RV_PLUGIN_LOAD through `entry` set, and of the session its `ctx`
    /// points at.
    pub(crate) fn new(entry: PluginEntry, plugin: *mut c_void, ctx: Box<Session>) -> Instance {
        Instance {
            entry,
            plugin,
            _ctx: ctx,
        }
    }

    /// The entry point every later call goes through.
    pub(crate) fn entry(&self) -> PluginEntry {
        self.entry
    }

    /// The pointer RV_PLUGIN_LOAD set, which every later call passes back
    /// and the loader never reads through.
    pub(crate) fn plugin(&self) -> *mut c_void {
        self.plugin
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        // SAFETY: an `Instance` is made only from a successful
        // RV_PLUGIN_LOAD, so `entry` follows the contract and `plugin` is
        // the pointer it set, and this drop is the only unload.
        unsafe { send_unload(self.entry, self.plugin) };
    }
}

// SAFETY: the `# Threads and lifetime` section of `runvil-plugin-sys` lets
// every verb but RV_PLUGIN_LOAD come on any thread, the loader never reads
// through `plugin`, and after its load returned the loader only frees the
// `ctx`, which any thread may do.
unsafe impl Send for Instance {}
// SAFETY: the same section lets calls that name one Plugin instance run at
// the same time, and `&self` only hands out the entry point and the
// pointer those calls pass back.
unsafe impl Sync for Instance {}

/// What a loaded Plugin owns: its instance and, for a library Plugin, its
/// library. Fields drop in declaration order, so the instance sends
/// RV_PLUGIN_UNLOAD before the library closes, with no hand-written `Drop`
/// for this struct. A linked Plugin has no library.
pub(crate) struct Loaded {
    instance: Instance,
    _library: Option<libloading::Library>,
}

impl Loaded {
    /// Owns `instance` and the `library` its entry point came from, if
    /// any.
    pub(crate) fn new(instance: Instance, library: Option<libloading::Library>) -> Loaded {
        Loaded {
            instance,
            _library: library,
        }
    }

    /// The live instance.
    pub(crate) fn instance(&self) -> &Instance {
        &self.instance
    }
}

/// Why one Plugin did not load, or one of its Packs did not go into the
/// registry: a `PluginLoadFailed` error with `message` and the `Reason`
/// fact `reason`, one of `open`, `missing_entry`, `refused`, `misuse`,
/// `status`, `undescribed`, `duplicate`, or `pack`.
pub(crate) fn make_load_error(reason: &str, message: impl Into<String>) -> Error {
    let code = ErrorCode::PluginLoadFailed;
    let mut error = Error::new(code, message, code.prose());
    error.facts.insert(ErrorFact::Reason, reason.into());
    error
}
