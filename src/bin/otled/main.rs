//! otled: an editor for .OTL files that works as the SideKick Plus outliner does.
//! So far only its key test exists.

mod keytest;
mod term;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--keytest"] => match keytest::run() {
            Ok(true) => {}
            Ok(false) => std::process::exit(1),
            Err(why) => {
                eprintln!("otled: {why}");
                std::process::exit(1);
            }
        },
        [file] if !file.starts_with('-') => {
            eprintln!("otled: the editor is not built yet; only --keytest works so far");
            std::process::exit(2);
        }
        _ => {
            eprintln!("Usage: otled FILE.OTL\n       otled --keytest");
            std::process::exit(2);
        }
    }
}
