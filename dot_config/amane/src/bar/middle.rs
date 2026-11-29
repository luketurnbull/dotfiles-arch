use amane::{
    Align::Center, Battery, Color, Radius, Rectangle, Row, Service, Size::Parent, Text, Weight,
    children,
};
use std::time::Duration;

struct Clock {
    time: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            time: amane::output("date +%H:%M"),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(10)
    }

    fn update(&mut self) -> bool {
        let time = amane::output("date +%H:%M");

        let changed = time != self.time;

        self.time = time;

        changed
    }
}

pub fn view() -> Rectangle {
    let clock = Clock::read();
    let battery = Battery::read();
    let battery_percentage = battery.percent();

    let children = children![
        Text::new(&clock.time)
            .size(14.0)
            .color(Color::WHITE)
            .weight(Weight::Bold),
        Text::new(battery_percentage.to_string() + "%")
            .size(14.0)
            .color(Color::WHITE)
            .weight(Weight::Bold),
    ];

    let rect = Rectangle::new()
        .width(140.0)
        .height(Parent)
        .align_child(Center, Center)
        .fill("#000000CC")
        .radius(Radius::Full)
        .child(Row::new(children).gap(25.0));

    return rect;
}
