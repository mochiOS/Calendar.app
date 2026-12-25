mod date;
mod store;
mod ui;

use appcore::prelude::*;

struct CalendarApp {
    view: ui::CalendarView,
}
impl App for CalendarApp {
    type Body = ui::CalendarView;
    fn new() -> Self {
        Self {
            view: ui::CalendarView::new(),
        }
    }
    fn window(&self) -> WindowOptions {
        WindowOptions::new(self.view.language().text("Calendar", "カレンダー"))
            .size_profile(appcore::viewkit::app::WindowProfile::Schedule)
            .resizable(true)
    }
    fn body(&self, _: &ViewContext) -> Self::Body {
        self.view.clone()
    }
}
fn main() -> Result<(), ViewKitError> {
    run::<CalendarApp>()
}
