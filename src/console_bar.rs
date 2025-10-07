use std::time::Duration;

use indicatif::ProgressBar;

/// Wrapper over ProgressBar just for simplicity
pub struct ConsoleBar {
    bar: ProgressBar,
}

impl ConsoleBar {

    pub fn new(message: &str) -> Self {
        let bar = ProgressBar::new_spinner()
            .with_message(message.to_owned());
        bar.enable_steady_tick(Duration::from_millis(100));
        Self {
            bar,
        }
    }

    pub fn finish(&self) {
        self.bar.finish();
    }

}