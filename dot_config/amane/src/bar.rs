mod left;
mod middle;

use amane::{
    Align, Full, Justify, Layer, LayerWindow, Monitor, Parent, Rectangle, Row, Vertical, Zone,
    children,
};

pub fn view(_: &Monitor) -> LayerWindow {
    let columns = children![
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .child(left::view()),
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(Align::Center, Align::Center)
            .child(middle::view()),
        Rectangle::new().width(Parent).height(Parent)
    ];

    LayerWindow::new()
        .width(Full)
        .height(32.0)
        .margin(amane::Margin {
            top: 4,
            right: 5,
            bottom: 5,
            left: 5,
        })
        .space(Zone::Reserve)
        .namespace("amane-bar")
        .layer(Layer::Top)
        .anchor_vertical(Vertical::Top)
        .child(Row::new(columns).justify(Justify::Center))
}
