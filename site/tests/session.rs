//! A demo that reads typed lines, fed as the page's input field feeds it.

use xetal_libraries_site::session::{reads_lines, Session, State};
use xetal_libraries_site::{library, store};

fn morse() -> &'static str {
    library("Strings").unwrap().demos.iter().find(|d| d.name == "morse").unwrap().source
}

/// Feed `line` and give what the program printed in answer.
fn answer(session: &mut Session, line: &str) -> String {
    session.feed(line);
    let before = session.text().len();
    assert!(matches!(session.advance(), State::Waiting), "{line:?}: not waiting for the next line");
    session.text()[before..].trim_end().to_string()
}

#[test]
fn morse_goes_both_ways_by_copy_and_paste() {
    store::install();
    let mut session = Session::start(morse(), 1).unwrap_or_else(|run| panic!("{}", run.err));
    assert!(matches!(session.advance(), State::Waiting));
    let code = answer(&mut session, "Hello, World 73!");
    assert_eq!(code, ".... . .-.. .-.. --- --..-- / .-- --- .-. .-.. -.. / --... ...-- -.-.--");
    assert_eq!(answer(&mut session, &code), "HELLO, WORLD 73!");
    let all = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,?'!/()&:;=+-_\"$@";
    let code = answer(&mut session, all);
    assert_eq!(answer(&mut session, &code), all);
    assert!(session.text().contains("> Hello, World 73!\n"), "the typed line is shown");
    session.feed("");
    match session.advance() {
        State::Done(run) => assert_eq!(run.err, ""),
        _ => panic!("an empty line ends it"),
    }
    assert!(session.text().ends_with("73\n"));
}

#[test]
fn only_programs_that_read_lines_get_the_input_field() {
    assert!(reads_lines(morse()));
    assert!(!reads_lines("# []R_EAD in a comment\n1 + 2"));
    assert!(reads_lines("\"# \" c_at []R_EAD @"));
    assert!(!reads_lines(library("Strings").unwrap().demos.iter().find(|d| d.name == "word-count").unwrap().source));
}

#[test]
fn a_program_that_does_not_load_is_a_finished_run() {
    store::install();
    let run = Session::start("line := []R_EAD @\n1 + \"a\"", 1).err().expect("a type error");
    assert!(run.err.contains("error["), "{}", run.err);
}
