mod bar;
mod launcher;

use amane::*;

fn main() {
    App::new()
        .window_per_monitor(bar::view)
        .ipc("toggle-launcher", launcher::toggle)
        .window(launcher::view)
        .run();
}
