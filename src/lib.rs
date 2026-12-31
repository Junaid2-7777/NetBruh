mod book;
mod demo;
mod engine;
mod model;
mod ui;
mod view;
mod win;
mod worker;

pub fn desktop() {
    ui::run(worker::Live::new());
}

struct Offline(view::View);
impl ui::Driver for Offline {
    const OFFLINE: bool = true;
    fn begin(&mut self, _: isize, _: bool) -> view::View {
        self.0.clone()
    }
    fn action(&mut self, a: view::Action) -> Option<view::View> {
        demo::change(&mut self.0, a);
        Some(self.0.clone())
    }
    fn read(&self) -> Option<view::View> {
        None
    }
}
pub fn preview() {
    ui::run(Offline(demo::sample(win::now())));
}
