// vim: shiftwidth=2

// Copied from totalmapper
#[allow(dead_code, unused_imports)]
mod key_codes;
#[allow(dead_code, unused_imports)]
mod events;
#[allow(dead_code, unused_imports)]
mod keys;
#[allow(dead_code, unused_imports)]
mod fancy_keys;
#[allow(dead_code, unused_imports)]
mod fancy_layout_interpreting;
#[allow(dead_code, unused_imports)]
mod layout_parsing_formatting;
#[allow(dead_code, unused_imports)]
mod char_production_map;
#[allow(dead_code, unused_imports)]
mod physical_keyboard_layouts;
#[allow(dead_code, unused_imports)]
mod layout_loading;
mod umapper_generation;
mod qmk_names;

use clap::{Arg, Command};

fn main() {
  let m =
    Command::new("umapper-layout-generate")
      .version(env!("CARGO_PKG_VERSION"))
      .author("Owen Healy <owen@owenehealy.com>")
      .about("Converts a totalmapper layout to umapper format")
      .arg(Arg::new("FILE")
        .required(true)
        .index(1)
        .help("The totalmapper layout file (JSON).")
      )
      .get_matches();
  
  let file = m.get_one::<String>("FILE").unwrap();
  
  match layout_loading::load_layout_from_file(file) {
    Err(e) => {
      eprintln!("Failed to load layout: {}", e);
      std::process::exit(1);
    },
    Ok(layout) => {
      match umapper_generation::format_layout(&qmk_names::key_names, &layout, &mut std::io::stdout()) {
        Ok(()) => (),
        Err(e) => {
          eprintln!("Failed to generate layout: {}", e);
          std::process::exit(1);
        }
      }
    }
  }
}
