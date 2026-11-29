use std::time::Duration;

use amane::{LayerWindow, Rectangle, Service, Size::Parent};

struct Launcher {
    open: bool,
}

impl Service for Launcher {
    fn new() -> Self {
        Self { open: false }
    }

    fn interval() -> Duration {
        Duration::from_secs(10000)
    }

    fn listen() {}
}

pub fn view() -> LayerWindow {
    let launcher = Launcher::read();

    LayerWindow::new()
        .width(400.0)
        .height(300.0)
        .namespace("amane-launcher")
        .visible(launcher.open)
        .anchor_vertical(amane::Vertical::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .radius(14.0)
                .fill("#00000066"),
        )
}

pub fn toggle(_: &[String]) -> String {
    let mut launcher = Launcher::write();

    launcher.open = !launcher.open;

    if launcher.open {
        String::from("opened")
    } else {
        String::from("closed")
    }
}
