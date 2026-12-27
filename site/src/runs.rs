//! Runs in a Web Worker that stays alive between runs. X_eTaL's runner
//! (`xetal-runner`) runs each program a slice at a time and posts its
//! output as it goes; its own page hook starts a new worker for every
//! run, and a new worker's WebAssembly starts on the browser's baseline
//! code, several times slower until the hot functions are optimized
//! (a featured scene: about 5 s cold, about 1 s warm). This hook keeps
//! one worker, started when the page loads, and replaces it only when a
//! run is stopped. A new worker first runs a short warm-up program
//! (`WARM`), whose output is not shown, so the hot functions are
//! optimized before the first real run. The worker, its messages and
//! what the page shows of a run are the runner's.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{ErrorEvent, MessageEvent, Worker};
use xetal_libraries_site::store::library_files;
use xetal_runner::{line_message, Action, Event, Mode, Output, Request};
use yew::prelude::*;

/// The warm-up a new worker runs before any run of the page: it reads
/// the largest library chain the featured demos import (Glass brings
/// Scene, RayTrace, Vector3 and Random) and runs a short loop through
/// the evaluator. Its output is dropped.
const WARM: &str = "\"gl:\" u_se< \"Glass\"\nu:s_tep := { s -> (s * 3 + 1) m_od 1000003 }\n200000 'u:s_tep p_ower 7\n";

/// The warm-up as the runner's request.
fn warm_request() -> String {
    Request { src: WARM.to_string(), seed: 1, mode: Mode::Run, boxed: false, frames: false, files: library_files() }.encode()
}

/// A handler the worker calls (a message, an error).
type Handler = Closure<dyn FnMut(JsValue)>;

/// The worker, whether it is ready for a run (loaded and warmed up), the
/// request waiting for that, and its handlers (kept alive with it).
struct Live {
    worker: Worker,
    ready: Rc<Cell<bool>>,
    /// The worker failed (a stack overflow, say): replace it before the next run.
    broken: Rc<Cell<bool>>,
    pending: Rc<RefCell<Option<String>>>,
    _handlers: [Handler; 2],
}

type Slot = Rc<RefCell<Option<Live>>>;

/// The runs of the page: what is shown, whether a worker could start,
/// and how to start, stop, clear and give a waiting program a line.
#[derive(Clone, PartialEq)]
pub struct Runs {
    pub output: Output,
    /// The browser could not start the worker: the page runs programs itself.
    pub unavailable: bool,
    pub start: Callback<Request>,
    pub stop: Callback<()>,
    pub clear: Callback<()>,
    pub type_line: Callback<String>,
}

/// The worker's script as a blob URL: trunk's loader shim with the
/// page's address as the base and this build's id on each file, so a
/// browser never runs a new page with a cached old worker.
fn worker_url() -> Option<String> {
    let base = web_sys::window()?.location().href().ok()?;
    let build = env!("XETAL_SITE_BUILD");
    let at = |file: &str| format!("new URL('{file}?v={build}', '{base}').href");
    let script = format!("importScripts({});wasm_bindgen({});", at("xetal-runner.js"), at("xetal-runner_bg.wasm"));
    let parts = js_sys::Array::of1(&JsValue::from_str(&script));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/javascript");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

/// A new worker whose events go to `state`; None when the browser
/// cannot start one.
fn spawn(state: &UseReducerDispatcher<Output>) -> Option<Live> {
    let worker = Worker::new(&worker_url()?).ok()?;
    let (ready, broken, pending) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)), Rc::new(RefCell::new(None::<String>)));
    let warming = Rc::new(Cell::new(false));
    let (s, w, r, p) = (state.clone(), worker.clone(), ready.clone(), pending.clone());
    let on_message = Handler::new(move |m: JsValue| {
        let m: MessageEvent = m.unchecked_into();
        let Some(event) = m.data().as_string().and_then(|t| Event::decode(&t)) else { return };
        if warming.get() {
            // The warm-up's events are not the page's; its end makes the worker ready.
            if matches!(event, Event::Done) {
                warming.set(false);
                r.set(true);
                if let Some(request) = p.borrow_mut().take() {
                    let _ = w.post_message(&request.as_str().into());
                }
            }
            return;
        }
        match &event {
            Event::Ready if !r.get() => {
                warming.set(true);
                let _ = w.post_message(&warm_request().as_str().into());
                return;
            }
            Event::Wrote(path, text) => drop(xetal_store::write(path, text)),
            _ => {}
        }
        s.dispatch(Action::Event(event));
    });
    let (s, b) = (state.clone(), broken.clone());
    let on_error = Handler::new(move |e: JsValue| {
        b.set(true);
        let e: ErrorEvent = e.unchecked_into();
        s.dispatch(Action::Event(Event::Err(format!("error[stopped]: the run failed in the browser: {}", e.message()))));
        s.dispatch(Action::Event(Event::Done));
    });
    worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    Some(Live { worker, ready, broken, pending, _handlers: [on_message, on_error] })
}

/// End the worker (a stopped run, or one that failed) and start its
/// replacement, so the next run need not wait for it to load.
fn replace(slot: &Slot, state: &UseReducerDispatcher<Output>) {
    if let Some(live) = slot.borrow_mut().take() {
        live.worker.terminate();
    }
    *slot.borrow_mut() = spawn(state);
}

#[hook]
pub fn use_runs() -> Runs {
    let state = use_reducer(Output::default);
    let slot: Slot = use_mut_ref(|| None);
    let unavailable = use_state(|| false);
    {
        // The worker loads with the page.
        let (slot, s, unavailable) = (slot.clone(), state.dispatcher(), unavailable.clone());
        use_effect_with((), move |_| {
            *slot.borrow_mut() = spawn(&s);
            if slot.borrow().is_none() {
                unavailable.set(true);
            }
        });
    }
    let running = state.running;
    let start = {
        let (slot, s) = (slot.clone(), state.dispatcher());
        Callback::from(move |req: Request| {
            let broken = slot.borrow().as_ref().is_some_and(|l| l.broken.get());
            if running || broken {
                replace(&slot, &s);
            }
            let Some(live) = slot.borrow().as_ref().map(|l| (l.worker.clone(), l.ready.clone(), l.pending.clone())) else { return };
            s.dispatch(Action::Start);
            let request = req.encode();
            match live.1.get() {
                true => drop(live.0.post_message(&request.as_str().into())),
                false => *live.2.borrow_mut() = Some(request),
            }
        })
    };
    let stop = {
        let (slot, s) = (slot.clone(), state.dispatcher());
        Callback::from(move |_: ()| {
            if running {
                replace(&slot, &s);
                s.dispatch(Action::Stop);
            }
        })
    };
    let clear = {
        let (slot, s) = (slot.clone(), state.dispatcher());
        Callback::from(move |_: ()| {
            if running {
                replace(&slot, &s);
            }
            s.dispatch(Action::Clear);
        })
    };
    let type_line = {
        let (slot, s) = (slot.clone(), state.dispatcher());
        Callback::from(move |text: String| {
            if let Some(live) = slot.borrow().as_ref() {
                let _ = live.worker.post_message(&line_message(&text).as_str().into());
            }
            s.dispatch(Action::Typed(text));
        })
    };
    Runs { output: (*state).clone(), unavailable: *unavailable, start, stop, clear, type_line }
}
