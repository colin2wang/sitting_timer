fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("resources/sitting_timer.ico");
    res.compile().unwrap();
}
