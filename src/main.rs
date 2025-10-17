// Importing dependencies
use cursive::views::{Dialog, TextView};
use cursive::{Cursive, CursiveExt};
use std::process::Command;

fn main() {
    // Create a new Cursive root
    let mut siv = Cursive::default();

    // Cross-platform command execution
    let output = if cfg!(target_os = "windows") {
        // Windows: use cmd
        Command::new("cmd")
            .args(&["/c", "dir"])
            .output()
            .expect("Failed to execute command!")
    } else {
        // Unix-like systems (Linux, macOS): use sh
        Command::new("sh")
            .args(&["-c", "ls -la"])
            .output()
            .expect("Failed to execute command!")
    };

    let output_str = String::from_utf8_lossy(&output.stdout);

    siv.add_layer(
        Dialog::around(TextView::new(output_str))
        .title("Command Output")
        .button("Quit", |s|s.quit())
    );
    siv.run();
}
