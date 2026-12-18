//! Every demo, run through xetal-play with the libraries' store (as the
//! browser runs it, seed 1, ASCII frames), prints what its reg-rs
//! baseline recorded; every library's types are what the page shows.

use xetal_libraries_site::{store, GROUPS, LIBRARIES};

#[test]
fn graphics_libraries_open_on_finished_scenes() {
    use xetal_libraries_site::{default_demo, library, reference_demo, FEATURED_SCENES};
    assert_eq!(FEATURED_SCENES.len(), 4);
    for &(name, demo, _, _) in FEATURED_SCENES {
        let lib = library(name).unwrap();
        assert_eq!(lib.demos[default_demo(lib)].name, demo, "{name}: initial demo");
        for (index, _) in lib.demos.iter().enumerate() {
            let scene = reference_demo(lib, index).expect("graphics diagnostic keeps a polished reference");
            assert!(scene.presentation_image().unwrap().starts_with("data:image/png;base64,"));
        }
    }
    let glass = library("Glass").unwrap();
    let diagnostic = glass.demos.iter().position(|d| d.name == "cap-convergence").unwrap();
    assert_eq!(reference_demo(glass, diagnostic).unwrap().name, "cap-convergence");
    let strings = library("Strings").unwrap();
    assert_eq!(default_demo(strings), 0);
    assert!(reference_demo(strings, 0).is_none());
}

#[test]
fn every_demo_runs_as_recorded() {
    store::install();
    xetal_grid::set_ascii(true);
    let mut n = 0;
    for lib in LIBRARIES {
        assert!(!lib.demos.is_empty(), "{} has no demo", lib.name);
        for demo in lib.demos {
            let run = xetal_play::run(demo.source, 1);
            assert_eq!(run.err, "", "{}/{}: error", lib.name, demo.name);
            // The command line reports each picture it writes ("drawn ..."); the browser shows it instead.
            let expected: String = demo.expected.lines().filter(|l| !l.starts_with("drawn ")).map(|l| format!("{l}\n")).collect();
            assert_eq!(run.out, expected, "{}/{}: output", lib.name, demo.name);
            if let Some(picture) = demo.picture {
                assert_eq!(run.pictures.first().map(String::as_str), Some(picture), "{}/{}: recorded color frame", lib.name, demo.name);
                assert!(picture.contains("rgb("), "{}/{}: scene has no RGB pixels", lib.name, demo.name);
            }
            if let Some(presentation) = demo.presentation {
                assert!(presentation.contains("data:image/png;base64,"), "{}/{}: lossless presentation image", lib.name, demo.name);
                assert!(presentation.contains("samples per pixel"), "{}/{}: presentation quality caption", lib.name, demo.name);
            }
            if matches!((lib.name, demo.name), ("Scene", "logo") | ("Extrusion", "logo") | ("RayTrace", "diagnostic") | ("Glass", "example") | ("Glass", "cap-convergence")) {
                assert!(demo.picture.is_some(), "{}/{}: graphical demo lacks its preview", lib.name, demo.name);
                assert!(!run.pictures.is_empty(), "{}/{}: graphical demo did not emit a picture", lib.name, demo.name);
            }
            n += 1;
        }
    }
    assert!(n >= LIBRARIES.len());
}

#[test]
fn every_library_checks_to_its_pinned_types() {
    store::install();
    for lib in LIBRARIES {
        // A macro-only library (Tags) pins its macros' types.
        let code = if lib.source.is_empty() { lib.macros } else { lib.source };
        let lines = xetal_play::check(code);
        assert_eq!(lines.join("\n") + "\n", lib.types, "{} types", lib.name);
    }
}

#[test]
fn the_catalog_has_every_library() {
    assert!(LIBRARIES.len() >= 8);
    for lib in LIBRARIES {
        assert!(!lib.alias.is_empty() && lib.alias.ends_with(':'), "{} alias", lib.name);
        assert!(lib.docs.contains("<table>"), "{} docs", lib.name);
    }
}

#[test]
fn pages_show_xetal_rendered_not_typed() {
    // Typed spellings that the rendered form always decorates.
    for lib in LIBRARIES {
        for typed in ["u_se&lt;", "r_/", " := ", "s_elect", "t_ally"] {
            assert!(!lib.docs.contains(typed), "{}: typed {typed:?} on its reference page", lib.name);
        }
        assert!(lib.docs.contains("class=\"c-"), "{}: nothing rendered", lib.name);
    }
}

#[test]
fn every_library_is_in_one_group() {
    for lib in LIBRARIES {
        let n = GROUPS.iter().filter(|(_, names)| names.contains(&lib.name)).count();
        assert_eq!(n, 1, "{} is in {n} groups (site/src/lib.rs GROUPS)", lib.name);
    }
    for (_, names) in GROUPS {
        for name in *names {
            assert!(xetal_libraries_site::library(name).is_some(), "group names {name}, no such library");
        }
    }
}

#[test]
fn expansions_of_system_macros() {
    use xetal_libraries_site::expansion;
    store::install();
    assert_eq!(expansion("1 + 2"), None);
    assert_eq!(expansion("\"t:\" u_se< \"Strings\"\nt:u_pper \"a\""), None);
    assert_eq!(
        expansion("\"n = 0\" i_f< \"0.0; 100 / n\""),
        Some(Ok("{ @ -> (n = 0) ? 0.0; 100 / n } @".to_string()))
    );
    assert!(matches!(expansion("\"c\" i_f< \"1\""), Some(Err(_))));
}

#[test]
fn expansion_marks_the_lines_a_macro_became() {
    use xetal_libraries_site::expansion_marked;
    store::install();
    let src = "n := 4\n\"n = 0\" i_f< \"0.0; 100 / n\"\nn + 1\n";
    let lines = expansion_marked(src).unwrap().unwrap();
    let changed: Vec<&str> = lines.iter().filter(|(_, c)| *c).map(|(l, _)| l.as_str()).collect();
    assert_eq!(changed, vec!["{ @ -> (n = 0) ? 0.0; 100 / n } @"]);
    assert_eq!(lines.len(), 3);
    assert!(expansion_marked("1 + 2").is_none());
}

#[test]
fn library_macros_run_and_expand_in_the_browser_store() {
    use xetal_libraries_site::{expansion, library};
    store::install();
    for name in ["Dates", "Polynomials", "Graphs"] {
        assert!(!library(name).unwrap().macros.is_empty(), "{name} has its .xtlm built in");
    }
    let src = "\"d:\" u_se< \"Dates\"\n@ d:d_ate< \"2026-10-03\"";
    assert_eq!(xetal_play::run(src, 1).out, "20729\n");
    let e = expansion(src).unwrap().unwrap();
    assert!(e.contains("20729"), "{e}");
    assert!(xetal_play::run("\"d:\" u_se< \"Dates\"\n@ d:d_ate< \"2026-02-30\"", 1).err.contains("bad-date"));
}

/// An equation call is drawn as math (X_eTaL MC32, ask X21): the
/// program is loaded from the libraries' store, Equations' `draws:`
/// macro gives the LaTeX, and the two strings become one `c-notation`
/// box after the macro's name (natively the LaTeX itself, escaped;
/// KaTeX typesets it in the browser). A reference page's inline code,
/// which is not a program, stays `decorated`.
#[test]
fn an_equation_call_is_drawn_as_math() {
    use xetal_libraries_site::drawn::program;
    use xetal_libraries_site::render::decorated;
    store::install();
    let src = "\"e:\" u_se< \"Equations\"\nx := 1.0 2.0 3.0\ns := \"S[] | \" e:e_q< \"sum i:=0..2 | x[i]\"\n";
    let html = program(src);
    assert!(html.contains("<span class=\"c-notation\">S = \\sum_{i=0}^{2} x_{i}</span>"), "{html}");
    assert!(!html.contains("sum i:=0..2"), "the typed strings are replaced: {html}");
    assert!(html.contains("c-macro"), "the macro name stays: {html}");
    assert!(decorated(src).contains("sum i:=0..2"));
}
