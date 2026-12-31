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

struct Offline;
impl ui::Driver for Offline {
    const OFFLINE: bool = true;
    fn begin(&mut self, _: isize, _: bool) -> view::View {
        demo::sample(win::now())
    }
    fn action(&mut self, a: view::Action, current: &mut view::View) {
        demo::change(current, a);
    }
    fn read(&self) -> Option<view::View> {
        None
    }
}
pub fn preview() {
    ui::run(Offline);
}
