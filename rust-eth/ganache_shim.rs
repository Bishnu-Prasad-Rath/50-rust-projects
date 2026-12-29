use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let status = Command::new(r"C:\Users\rbish\AppData\Roaming\npm\ganache-cli.cmd")
        .args(&args)
        .status()
        .expect("failed to run ganache-cli.cmd");
    std::process::exit(status.code().unwrap_or(1));
}
