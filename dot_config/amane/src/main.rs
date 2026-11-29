mod bar;
mod launcher;

use amane::*;

fn main() {
    App::new()
        .ipc("toggle-launcher", launcher::toggle)
        .window_per_monitor(bar::view)
        .run();
}
