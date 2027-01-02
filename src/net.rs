//! Fetching from JPL, and the clock. In the browser there is no fetching: JPL's
//! services do not accept requests from another page.

use std::sync::mpsc::Receiver;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub enum NetError {
    /// No answer: offline, or the service is unreachable.
    Unreachable,
    /// The service answered with an HTTP error.
    Status(u16),
}

pub type Answers = Result<Vec<String>, NetError>;

/// Whether this build can ask JPL.
pub const ONLINE: bool = cfg!(not(target_arch = "wasm32"));

/// Asks for each address in turn on another thread; `wake` runs at the end.
#[cfg(not(target_arch = "wasm32"))]
pub fn fetch(urls: Vec<String>, wake: impl FnOnce() + Send + 'static) -> Receiver<Answers> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let answers = urls.iter().map(|url| get(url)).collect();
        // The window may be gone by now.
        let _ = sender.send(answers);
        wake();
    });
    receiver
}

#[cfg(not(target_arch = "wasm32"))]
fn get(url: &str) -> Result<String, NetError> {
    /// A long vector table is about a megabyte.
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let failed = |error| match error {
        ureq::Error::StatusCode(code) => NetError::Status(code),
        _ => NetError::Unreachable,
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(90)))
        // JPL's fair use policy asks for name, version and a way to get in touch.
        .user_agent(concat!(
            "OrbitCalc/",
            env!("CARGO_PKG_VERSION"),
            " (+",
            env!("CARGO_PKG_REPOSITORY"),
            ")"
        ))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(failed)?;
    let body = response.body_mut().with_config().limit(MAX_BYTES);
    body.read_to_string().map_err(failed)
}

#[cfg(target_arch = "wasm32")]
pub fn fetch(_urls: Vec<String>, _wake: impl FnOnce() + Send + 'static) -> Receiver<Answers> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let _ = sender.send(Err(NetError::Unreachable));
    receiver
}

/// The current UTC Julian day.
pub fn now() -> f64 {
    #[cfg(target_arch = "wasm32")]
    let seconds = js_sys::Date::now() / 1e3;
    #[cfg(not(target_arch = "wasm32"))]
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    orbitcalc::physics::time::unix_to_julian_day(seconds)
}
