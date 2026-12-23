//! The Secret Service through libsecret, called by hand: a schema and the three password calls, nothing else. The calls block and may
//! wait for the user to unlock the keyring, so they run on worker threads. A token goes through here as a C string and is wiped when
//! libsecret frees what it lends back; it is never printed, and the errors carry only libsecret's own words.

use std::ffi::{CStr, CString, c_char, c_int};
use std::ptr;
use std::sync::OnceLock;

use atlas_github::{TokenStore, TokenStoreError};
use gtk::gio::ffi::GCancellable;
use gtk::glib::ffi::{GError, gboolean};
use gtk::glib::translate::FromGlibPtrFull;
use gtk::glib;

// The schema is opaque here: `secret_schema_new` builds it, so the 32-slot layout of the C struct is not copied into this file.
#[repr(C)]
struct SecretSchema {
    _private: [u8; 0],
}

const SCHEMA_NONE: c_int = 0;
const ATTRIBUTE_STRING: c_int = 0;
const SCHEMA_NAME: &CStr = c"dev.gitatlas.GitAtlas.token";
const DEFAULT_COLLECTION: &CStr = c"default";

#[link(name = "secret-1")]
unsafe extern "C" {
    fn secret_schema_new(name: *const c_char, flags: c_int, ...) -> *mut SecretSchema;
    fn secret_password_store_sync(
        schema: *const SecretSchema,
        collection: *const c_char,
        label: *const c_char,
        password: *const c_char,
        cancellable: *mut GCancellable,
        error: *mut *mut GError,
        ...
    ) -> gboolean;
    fn secret_password_lookup_sync(schema: *const SecretSchema, cancellable: *mut GCancellable, error: *mut *mut GError, ...) -> *mut c_char;
    fn secret_password_clear_sync(schema: *const SecretSchema, cancellable: *mut GCancellable, error: *mut *mut GError, ...) -> gboolean;
    fn secret_password_free(password: *mut c_char);
}

// The one schema of the process, made on first use and never freed, as a C program keeps a static one. Making it on every call
// raced: libsecret registers an enum type the first time, and two threads doing it together broke each other.
struct Schema(*mut SecretSchema);

// Nothing changes it after it is made.
unsafe impl Send for Schema {}
unsafe impl Sync for Schema {}

fn schema() -> Result<*const SecretSchema, TokenStoreError> {
    static SCHEMA: OnceLock<Option<Schema>> = OnceLock::new();
    // The attributes a token is found by: which app's, and for which host. Each is a name and a type, and a null ends the list.
    let made = SCHEMA.get_or_init(|| {
        let schema = unsafe {
            secret_schema_new(SCHEMA_NAME.as_ptr(), SCHEMA_NONE, c"service".as_ptr(), ATTRIBUTE_STRING, c"host".as_ptr(), ATTRIBUTE_STRING, ptr::null::<c_char>())
        };
        (!schema.is_null()).then_some(Schema(schema))
    });
    made.as_ref().map(|schema| schema.0 as *const SecretSchema).ok_or_else(|| TokenStoreError("libsecret could not make its schema".into()))
}

fn c_text(text: &str, what: &str) -> Result<CString, TokenStoreError> {
    CString::new(text).map_err(|_| TokenStoreError(format!("The {what} holds a character that cannot be stored")))
}

// Takes over the error libsecret filled in, if it did.
fn failure(error: *mut GError, fallback: &str) -> TokenStoreError {
    if error.is_null() {
        return TokenStoreError(fallback.to_string());
    }
    let error = unsafe { glib::Error::from_glib_full(error) };
    TokenStoreError(error.message().to_string())
}

/// The tokens of one app in the user's default keyring, found by the app's name (`service`) and the host.
pub struct SecretStore {
    service: CString,
}

impl SecretStore {
    pub fn new(service: &str) -> Self {
        Self { service: CString::new(service).expect("a service name has no NUL") }
    }
}

impl TokenStore for SecretStore {
    fn read(&self, host: &str) -> Result<Option<String>, TokenStoreError> {
        let (schema, host) = (schema()?, c_text(host, "host")?);
        let mut error = ptr::null_mut();
        let found = unsafe {
            secret_password_lookup_sync(
                schema,
                ptr::null_mut(),
                &mut error,
                c"service".as_ptr(),
                self.service.as_ptr(),
                c"host".as_ptr(),
                host.as_ptr(),
                ptr::null::<c_char>(),
            )
        };
        if !error.is_null() {
            return Err(failure(error, "The Secret Service could not be read"));
        }
        if found.is_null() {
            return Ok(None);
        }
        let token = unsafe { CStr::from_ptr(found) }.to_str().map(str::to_string);
        unsafe { secret_password_free(found) };
        token.map(Some).map_err(|_| TokenStoreError("The saved token is not readable text".into()))
    }

    fn save(&self, host: &str, token: &str) -> Result<(), TokenStoreError> {
        let (schema, host_text, token_text) = (schema()?, c_text(host, "host")?, c_text(token, "token")?);
        let label = c_text(&format!("Git Atlas token for {host}"), "host")?;
        let mut error = ptr::null_mut();
        let stored = unsafe {
            secret_password_store_sync(
                schema,
                DEFAULT_COLLECTION.as_ptr(),
                label.as_ptr(),
                token_text.as_ptr(),
                ptr::null_mut(),
                &mut error,
                c"service".as_ptr(),
                self.service.as_ptr(),
                c"host".as_ptr(),
                host_text.as_ptr(),
                ptr::null::<c_char>(),
            )
        };
        if stored == 0 { Err(failure(error, "The Secret Service refused the token")) } else { Ok(()) }
    }

    fn delete(&self, host: &str) -> Result<(), TokenStoreError> {
        let (schema, host) = (schema()?, c_text(host, "host")?);
        let mut error = ptr::null_mut();
        // False with no error is nothing to remove, which is what was asked for.
        unsafe {
            secret_password_clear_sync(
                schema,
                ptr::null_mut(),
                &mut error,
                c"service".as_ptr(),
                self.service.as_ptr(),
                c"host".as_ptr(),
                host.as_ptr(),
                ptr::null::<c_char>(),
            )
        };
        if error.is_null() { Ok(()) } else { Err(failure(error, "The Secret Service could not remove the token")) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // These use the Secret Service of the session they run in, so they are ignored, and they refuse to run unless
    // tools/private-keyring.sh made that session: they never reach a real keyring.
    fn store(service: &str) -> SecretStore {
        assert!(std::env::var_os("ATLAS_PRIVATE_KEYRING").is_some(), "run these with tools/private-keyring.sh");
        SecretStore::new(service)
    }

    #[test]
    #[ignore = "needs tools/private-keyring.sh"]
    fn a_token_is_saved_read_replaced_and_removed_per_host() {
        let store = store("git-atlas-test-one");
        assert_eq!(store.read("github.com"), Ok(None));
        store.save("github.com", "first-made-up-token").unwrap();
        store.save("ghe.example.com", "second-made-up-token").unwrap();
        assert_eq!(store.read("github.com"), Ok(Some("first-made-up-token".into())));
        store.save("github.com", "replacing-made-up-token").unwrap();
        assert_eq!(store.read("github.com"), Ok(Some("replacing-made-up-token".into())));
        assert_eq!(store.read("ghe.example.com"), Ok(Some("second-made-up-token".into())));
        store.delete("github.com").unwrap();
        assert_eq!(store.read("github.com"), Ok(None));
        assert_eq!(store.read("ghe.example.com"), Ok(Some("second-made-up-token".into())));
        store.delete("ghe.example.com").unwrap();
    }

    #[test]
    #[ignore = "needs tools/private-keyring.sh"]
    fn removing_a_token_that_is_not_there_is_not_an_error() {
        let store = store("git-atlas-test-two");
        assert_eq!(store.delete("never-saved.example.com"), Ok(()));
        assert_eq!(store.read("never-saved.example.com"), Ok(None));
    }

    #[test]
    #[ignore = "needs tools/private-keyring.sh"]
    fn another_app_name_does_not_see_the_token() {
        let (real, stand_in) = (store("git-atlas-test-three"), store("git-atlas-test-three-stand-in"));
        real.save("github.com", "made-up-token").unwrap();
        assert_eq!(stand_in.read("github.com"), Ok(None));
        stand_in.delete("github.com").unwrap();
        assert_eq!(real.read("github.com"), Ok(Some("made-up-token".into())));
        real.delete("github.com").unwrap();
    }

    #[test]
    #[ignore = "needs tools/private-keyring.sh"]
    fn a_long_token_with_unusual_characters_comes_back_whole() {
        let store = store("git-atlas-test-four");
        let token = format!("github_pat_{}é-_=+/", "Ab9".repeat(90));
        store.save("github.com", &token).unwrap();
        assert_eq!(store.read("github.com"), Ok(Some(token)));
        store.delete("github.com").unwrap();
    }

    #[test]
    fn a_token_that_cannot_be_stored_is_refused_without_repeating_it() {
        let store = SecretStore::new("git-atlas-test-never-used");
        let error = store.save("github.com", "made-up\0token").unwrap_err();
        assert!(error.0.contains("cannot be stored") && !error.0.contains("made-up"), "{error}");
        assert!(store.read("bad\0host").unwrap_err().0.contains("host"));
    }
}
