fn main() {
    if std::env::var("TARGET")
        .unwrap()
        .contains("windows")
    {
        let mut res = winres::WindowsResource::new();

        res.set_icon("assets/app.ico");

        res.set("FileDescription", "Autohide-Dock");
        res.set("ProductName", "Autohide-Dock");
        res.set("InternalName", "Autohide-Dock");
        res.set("OriginalFilename", "Autohide-Dock.exe");

        res.compile().unwrap();
    }
}