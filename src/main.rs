use std::{env, path::Path, process::ExitCode};
fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if !(args.len() == 2 || args.len() == 3 && args[2] == "--strict") || args[0] != "scan" {
        eprintln!("Usage: assetguard scan DIRECTORY [--strict]");
        return ExitCode::from(2);
    }
    match assetguard::scan(Path::new(&args[1]), args.len() == 3) {
        Ok(findings) => {
            for f in &findings {
                println!("{f}");
            }
            println!("{} findings", findings.len());
            ExitCode::from(u8::from(!findings.is_empty()))
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
