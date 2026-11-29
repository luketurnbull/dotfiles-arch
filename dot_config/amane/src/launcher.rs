struct Launcher {
    open: bool,
}

impl Service for Launcher {
    fn new -> Self {
        Self {
            open: false
        }
    }
}
