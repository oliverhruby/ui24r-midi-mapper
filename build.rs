// Embed PE version metadata required for Windows code signing (SignPath Foundation).
#[cfg(target_os = "windows")]
fn main() {
    let version = env!("CARGO_PKG_VERSION");
    let mut res = winres::WindowsResource::new();
    res.set("ProductName", "UI24R MIDI Mapper");
    res.set("CompanyName", "Oliver Hruby");
    res.set(
        "FileDescription",
        "Map MIDI controllers to a Soundcraft Ui24R mixer",
    );
    res.set("LegalCopyright", "Copyright (c) Oliver Hruby. MIT License.");
    res.set("OriginalFilename", "ui24r-midi-mapper.exe");
    res.set("ProductVersion", version);
    res.set("FileVersion", version);
    res.compile()
        .expect("failed to embed Windows version resource");
}

#[cfg(not(target_os = "windows"))]
fn main() {}
