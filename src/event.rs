use crossterm::event::{self, Event as CEvent, KeyEvent};
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc;

/// Events produced by the background input thread.
pub enum Event {
    /// A key was pressed.
    Key(KeyEvent),
    /// Periodic tick to allow the UI to refresh.
    Tick,
}

/// Spawn a background thread that polls crossterm for keyboard input.
/// Events are sent through an unbounded tokio channel for async consumption.
pub fn start() -> mpsc::UnboundedReceiver<Event> {
    let (tx, rx) = mpsc::unbounded_channel();

    thread::spawn(move || {
        loop {
            // Poll for input every 100ms; send Tick if no key is ready.
            if event::poll(Duration::from_millis(100)).ok().is_some_and(|v| v) {
                if let Ok(CEvent::Key(key)) = event::read() {
                    if tx.send(Event::Key(key)).is_err() {
                        break;
                    }
                }
            } else {
                if tx.send(Event::Tick).is_err() {
                    break;
                }
            }
        }
    });

    rx
}
