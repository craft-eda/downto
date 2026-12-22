//! A session reused from one input to the next, for tests that analyse
//! many independent inputs on the workers of `downto_testdata::pool`.
#![allow(dead_code)]
use downto::SourceId;
use downto::api::{Intrinsics, Session, StdLibraries};

/// Host files as (path, library, text), owned.
pub type Owned = Vec<(String, String, String)>;

/// A session whose analysis of the bundled standard libraries is kept from
/// one input to the next.
pub struct Reused {
    session: Session,
    files: u32,
}

impl Reused {
    pub fn new() -> Self {
        Self {
            session: Session::default(),
            files: 0,
        }
    }

    /// The session with `files` as its only host files, with ids from 0 in
    /// the order given, every option at its default and no executions
    /// counted. The files of the previous input are removed first, so the
    /// new ones are new inputs, analysed as in a fresh session; only what
    /// was analysed of the bundled libraries is reused.
    pub fn load(&mut self, files: &[(&str, &str, &str)]) -> &mut Session {
        let s = &mut self.session;
        for id in 0..self.files {
            s.remove_file(SourceId(id));
        }
        s.set_strict(false);
        s.set_intrinsics(Intrinsics::On);
        s.set_std(StdLibraries::Bundled);
        s.set_external_libraries(&[]);
        for (i, (path, library, text)) in files.iter().enumerate() {
            s.set_file(SourceId(i as u32), path, library, *text);
        }
        self.files = files.len() as u32;
        s.take_executions();
        s
    }
}

impl Default for Reused {
    fn default() -> Self {
        Self::new()
    }
}
