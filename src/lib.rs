mod book;
mod demo;
mod engine;
mod logs;
mod model;
mod ui;
mod view;
mod win;
mod worker;

pub fn desktop() {
    ui::run(worker::Live::new());
}

#[derive(Default)]
struct Offline {
    logs: logs::Writer,
    folder: Option<std::path::PathBuf>,
}
impl ui::Driver for Offline {
    const OFFLINE: bool = true;
    fn begin(&mut self, _: isize, _: bool) -> view::View {
        demo::sample(win::now())
    }
    fn action(&mut self, a: view::Action, current: &mut view::View) {
        if matches!(a, view::Action::Sample(_)) {
            // A new fictional scenario starts a separate, in-memory history.
            self.folder = None;
            self.logs = logs::Writer::default();
        }
        if let (Some(dir), view::Action::Edit(_, view::Change::ClearToday(day))) =
            (&self.folder, &a)
        {
            if win::calendar::local(current.time.utc).is_none_or(|now| now.date != *day)
                || logs::clear_today(dir, *day).is_err()
            {
                current.note = Some("Couldn’t clear the sample logs.");
                return;
            }
        }
        demo::change(current, a);
        if let Some(dir) = &self.folder {
            if self
                .logs
                .append(dir, &current.book.history, &mut current.book.pending_logs)
                .is_err()
            {
                current.note = Some(logs::WRITE_FAILED);
            }
        }
    }
    fn log_folder(&mut self, current: &mut view::View) -> Result<std::path::PathBuf, ()> {
        // Only materialize sample data on explicit request. Never open the
        // live app's private directory, even if its owner is also running.
        if self.folder.is_none() {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| ())?
                .as_nanos();
            let dir = std::env::temp_dir().join(format!("NetBruh-Preview-{stamp}"));
            std::fs::create_dir(&dir).map_err(|_| ())?;
            self.folder = Some(dir);
            current.book.pending_logs = current.book.history.len();
        }
        let dir = self.folder.as_ref().ok_or(())?;
        self.logs
            .append(dir, &current.book.history, &mut current.book.pending_logs)
            .map_err(|_| ())?;
        Ok(dir.clone())
    }
    fn read(&self) -> Option<view::View> {
        None
    }
}
pub fn preview() {
    ui::run(Offline::default());
}
