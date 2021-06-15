
// vim: shiftwidth=2

mod key_codes;
mod keys;
mod umapper_generation;
mod layout_loading;
mod tmk_names;

use clap::{Arg, App};

fn main() {
  let mut app =
    App::new("umapper-layout-generate")
      .version("1.0.0")
      .author("Owen Healy <owen@owenehealy.com>")
      .about("Converts a totalmapper layout to umapper format")
      .arg(Arg::new("FILE")
        .required(true)
        .index(1)
        .about("The layout file.")
      );
      
  let m = app.clone().get_matches();
  
  let file = m.value_of("FILE");
  
  match file {
    None => {
      app.print_long_help().unwrap();
    },
    Some(file) => {
      match layout_loading::load_layout_from_file(file) {
        Err(e) => {
          println!("Failed to load layout: {}", e);
        },
        Ok(layout) => {
          umapper_generation::format_layout(&tmk_names::keys()[..], &tmk_names::key_names, &layout, &mut std::io::stdout()).unwrap();
        }
      }
    }
  }
}
