//! The engine in a browser: with no thread of its own, it runs on GPUI's
//! main thread, pumped when it is sent something and by GPUI's timers.

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    sync::Arc,
};

use nsh_core::time::Instant;
use nsh_engine::{EngineConfig, EngineControl, LocalEngine, MountSink};

use crate::{rt, text::GpuiTextEngine};

thread_local! {
    static ENGINES: RefCell<Vec<Weak<Running>>> = const { RefCell::new(Vec::new()) };
}

struct Running {
    id: u64,
    engine: RefCell<LocalEngine<GpuiTextEngine>>,
    /// Counts the timers set: only the last one pumps.
    timer: Cell<u64>,
}

/// The counterpart of [`nsh_engine::Engine`], as [`crate::surface`] uses it.
pub(crate) struct Engine {
    running: Rc<Running>,
}

impl Engine {
    pub(crate) fn start_with<S: MountSink>(
        config: EngineConfig,
        text: impl FnOnce() -> GpuiTextEngine,
        sink: S,
        setup: impl FnOnce(&EngineControl),
    ) -> Result<Self, String> {
        thread_local! {
            static NEXT_ID: Cell<u64> = const { Cell::new(0) };
        }
        let mut engine =
            LocalEngine::start_with(config, text(), sink, setup).ok_or("the app did not start")?;
        let id = NEXT_ID.replace(NEXT_ID.get() + 1);
        engine.set_wake(Arc::new(move || rt::invoke(move || pump(id))));
        let running = Rc::new(Running {
            id,
            engine: RefCell::new(engine),
            timer: Cell::new(0),
        });
        ENGINES.with_borrow_mut(|engines| {
            engines.retain(|engine| engine.strong_count() > 0);
            engines.push(Rc::downgrade(&running));
        });
        rt::invoke(move || pump(id));
        Ok(Engine { running })
    }

    pub(crate) fn control(&self) -> EngineControl {
        self.running.engine.borrow().control()
    }
}

fn running(id: u64) -> Option<Rc<Running>> {
    ENGINES.with_borrow(|engines| {
        engines
            .iter()
            .filter_map(Weak::upgrade)
            .find(|engine| engine.id == id)
    })
}

/// Runs what waits in the engine, and sets a timer for what is due later.
fn pump(id: u64) {
    let Some(running) = running(id) else { return };
    let Ok(mut engine) = running.engine.try_borrow_mut() else {
        // Asked for from inside a pump: again after it.
        rt::after_ms(0, move || pump(id));
        return;
    };
    let due = engine.pump();
    drop(engine);

    let timer = running.timer.get() + 1;
    running.timer.set(timer);
    let Some(due) = due else { return };
    let wait = due.saturating_duration_since(Instant::now()).as_millis() as u64;
    rt::after_ms(wait.max(1), move || {
        if self::running(id).is_some_and(|running| running.timer.get() == timer) {
            pump(id);
        }
    });
}

/// Pumps every engine, soon.
pub(crate) fn pump_all() {
    rt::invoke(|| {
        let ids: Vec<u64> = ENGINES.with_borrow(|engines| {
            let live = engines.iter().filter_map(Weak::upgrade);
            live.map(|engine| engine.id).collect()
        });
        ids.into_iter().for_each(pump);
    });
}
