use amane::{
    Center, Color, Radius, Rectangle, Row, Service, Size::Parent, Text, Weight::Bold, Widget,
    Workspace, Workspaces,
};

pub fn view() -> Row {
    let workspaces = Workspaces::read();

    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();

    for workspace in workspaces.list() {
        buttons.push(Box::new(button(workspace)));
    }

    Row::new(buttons).gap(2.0)
}

fn button(workspace: &Workspace) -> Rectangle {
    let id = workspace.id();

    let rect = Rectangle::new()
        .width(32.0)
        .height(Parent)
        .align_child(Center, Center)
        .radius(Radius::Full)
        .on_click(move |_| Workspaces::focus(id))
        .child(
            Text::new(workspace.index().to_string())
                .size(14.0)
                .weight(Bold)
                .color(Color::WHITE),
        );

    if workspace.focused() {
        return rect.fill("#000000CC");
    }

    if workspace.windows() > 0 {
        return rect.fill("#00000077").opacity(0.8);
    }

    return rect.opacity(0.0);
}
