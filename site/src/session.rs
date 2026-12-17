//! A program that reads typed lines (`[]R_EAD`), run for a page: it
//! stops where it reads and goes on from there when the page feeds it
//! the line typed in its input field.

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use xetal_play::{Interactive, Run, Step};

/// What the program has printed, shared with the page.
#[derive(Clone, Default)]
struct Printed(Rc<RefCell<Vec<u8>>>);

impl Write for Printed {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Where a program is when the page has control again.
pub enum State {
    /// It wants a line: feed it one.
    Waiting,
    /// It finished, or stopped with an error.
    Done(Run),
    /// It wants a single key or an event, which this page does not give.
    Unsupported,
}

pub struct Session {
    run: Interactive,
    printed: Printed,
}

/// Whether a program asks for typed lines, so that it needs a session.
pub fn reads_lines(src: &str) -> bool {
    src.lines().any(|l| !l.trim_start().starts_with('#') && l.contains("[]R_EAD"))
}

impl Session {
    /// Load and check `src`; one that does not load is a finished run.
    pub fn start(src: &str, seed: u64) -> Result<Session, Run> {
        let printed = Printed::default();
        let run = Interactive::start(src, seed, Box::new(printed.clone()))?;
        Ok(Session { run, printed })
    }

    /// Run until the program wants a line or ends.
    pub fn advance(&mut self) -> State {
        loop {
            match self.run.step(1_000_000) {
                Step::Running => {}
                Step::Waiting => return State::Waiting,
                Step::WaitingKey | Step::WaitingEvent => return State::Unsupported,
                Step::Done(run) => return State::Done(run),
            }
        }
    }

    /// Give the waiting program a line, shown after a `>` in its output.
    pub fn feed(&mut self, line: &str) {
        self.printed.0.borrow_mut().extend_from_slice(format!("> {line}\n").as_bytes());
        self.run.feed(line.to_string());
    }

    /// Everything printed so far, and the lines fed.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.printed.0.borrow()).into_owned()
    }
}
