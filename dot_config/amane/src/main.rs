mod bar;

use amane::*;

fn main() {
    App::new().window_per_monitor(bar::view).run();
}

// fn view() -> LayerWindow {
//     return LayerWindow::new()
//         .width(400.0)
//         .height(400.0)
//         .space(Zone::Ignore)
//         .layer(Layer::Top)
//         .anchor_vertical(Vertical::Top)
//         .child(
//             Rectangle::new()
//                 .width(Parent)
//                 .height(Parent)
//                 .fill("#FF0000"),
//         );
// }
