use std::sync::OnceLock;
use std::time::Instant;

static STARTED: OnceLock<Instant> = OnceLock::new();

pub fn mark_startup() {
    started_at();
}

pub(crate) fn started_at() -> Instant {
    *STARTED.get_or_init(Instant::now)
}
