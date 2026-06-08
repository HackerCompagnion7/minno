//! Minno – A lightweight TUI text editor for Termux, inspired by GNU Nano.
//!
//! Designed to be:
//!   - Extremely lightweight and fast to start
//!   - Easy for beginners
//!   - Professional and modern looking
//!   - Compatible with small Android screens (Termux)
//!
//! Usage: minno [filename]

mod buffer;
mod config;
mod editor;
mod keybind;
mod search;
mod syntax;
mod terminal;
mod theme;
mod ui;

use editor::Editor;
use std::env;
use std::io::{self, stdout};
use std::path::PathBuf;

fn print_usage() {
    eprintln!("Minno {} – editor de texto ligero para Termux", env!("CARGO_PKG_VERSION"));
    eprintln!();
    eprintln!("USO:");
    eprintln!("    minno [archivo]");
    eprintln!();
    eprintln!("OPCIONES:");
    eprintln!("    -h, --help     Mostrar esta ayuda");
    eprintln!("    -v, --version  Mostrar versión");
    eprintln!();
    eprintln!("ATAJOS PRINCIPALES:");
    eprintln!("    ^G  Ayuda         ^X  Salir");
    eprintln!("    ^O  Guardar       ^S  Guardar");
    eprintln!("    ^W  Buscar        ^K  Cortar línea");
    eprintln!("    ^U  Pegar         ^Z  Deshacer");
    eprintln!("    M-l  Núms. línea  M-t  Cambiar tema");
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    // Parse command-line arguments.
    let mut filepath: Option<PathBuf> = None;

    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            "-v" | "--version" => {
                println!("minno {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            s if s.starts_with('-') => {
                eprintln!("Opción desconocida: {}", s);
                print_usage();
                std::process::exit(1);
            }
            _ => {
                filepath = Some(PathBuf::from(arg));
            }
        }
    }

    // Initialise the terminal in raw mode.
    let _term = terminal::Terminal::init()?;

    // Set up a panic hook that restores the terminal before printing the panic.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = terminal::Terminal::restore();
        default_hook(info);
    }));

    let result = (|| -> io::Result<()> {
        let mut editor = Editor::new(filepath)?;
        let mut stdout = stdout();
        editor.run(&mut stdout)
    })();

    // Always restore the terminal, even on error.
    let _ = terminal::Terminal::restore();

    result
}
