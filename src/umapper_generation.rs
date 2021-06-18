
// vim: shiftwidth=2

use crate::keys::Layout;
use crate::keys::KeyCode;
use std::collections::HashMap;
use std::io::Write;

#[derive(Debug, Clone)]
struct Variant {
  modifiers: Vec<KeyCode>,
  result: Vec<KeyCode>,
  absorbing: Vec<KeyCode>
}

#[derive(Debug, Clone)]
struct LayoutByHitKey {
  mappings: HashMap<KeyCode, Vec<Variant>>
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct ModIndex(i32);

#[derive(Debug, Clone, Copy)]
enum OutputMod {
  LeftShift,
  RightShift,
  LeftAlt,
  RightAlt,
  LeftCtrl,
  RightCtrl,
  LeftMeta,
  RightMeta
}

struct UMapperMapping {
  input_modifiers: Vec<ModIndex>,
  absorbing_modifiers: Vec<ModIndex>,
  output_modifiers: Vec<OutputMod>,
  action_key: KeyCode
}

enum UMapperKeyDefinition {
  ActionKey {
    mappings: Vec<UMapperMapping>
  },
  ModifierKey {
    internal_modifiers: Vec<ModIndex>,
    output_modifiers: Vec<OutputMod>
  }
}

struct UMapperLayout {
  key_definitions: HashMap<KeyCode, UMapperKeyDefinition>
}

fn arrange_by_hit_key(layout: &Layout) -> LayoutByHitKey {
  let mut working: HashMap<KeyCode, Vec<Variant>> = HashMap::new();
  
  for m in &layout.mappings {
    let from = &m.from;
    
    let hit_key = from[from.len()-1].clone();
    
    let modifiers = from[0 .. from.len()-1].to_vec();
    let result = m.to.clone();
    
    let variant = Variant {
      modifiers,
      result,
      absorbing: m.absorbing.clone()
    };
    
    match working.get_mut(&hit_key) {
      None => {working.insert(hit_key, vec![variant]);},
      Some(existing) => existing.push(variant)
    };
  }
  
  LayoutByHitKey {
    mappings: working
  }
}

fn is_modifier(k: &KeyCode) -> bool {
     *k == KeyCode::LEFTSHIFT
  || *k == KeyCode::RIGHTSHIFT
  || *k == KeyCode::LEFTCTRL
  || *k == KeyCode::RIGHTCTRL
  || *k == KeyCode::LEFTALT
  || *k == KeyCode::RIGHTALT
  || *k == KeyCode::LEFTMETA
  || *k == KeyCode::RIGHTMETA
}

fn all_modifiers(keys: &Vec<KeyCode>) -> bool {
  keys.iter().all(|k| is_modifier(k))
}

fn to_modifier(k: &KeyCode) -> Option<OutputMod> {
  match k {
    KeyCode::LEFTSHIFT => Some(OutputMod::LeftShift),
    KeyCode::RIGHTSHIFT => Some(OutputMod::RightShift),
    KeyCode::LEFTCTRL => Some(OutputMod::LeftCtrl),
    KeyCode::RIGHTCTRL => Some(OutputMod::RightCtrl),
    KeyCode::LEFTALT => Some(OutputMod::LeftAlt),
    KeyCode::RIGHTALT => Some(OutputMod::RightAlt),
    KeyCode::LEFTMETA => Some(OutputMod::LeftMeta),
    KeyCode::RIGHTMETA => Some(OutputMod::RightMeta),
    _ => None
  }
}

fn to_modifiers(keys: &[KeyCode]) -> Vec<OutputMod> {
  keys.iter().flat_map(|k| to_modifier(k).clone()).collect()
}

fn build_umapper_layout(layout: &LayoutByHitKey) -> UMapperLayout {
  let mut mod_index_table: HashMap<KeyCode, ModIndex> = HashMap::new();
  let mut mod_index_counter: i32 = 0;
  
  for m in &layout.mappings {
    let variants = m.1;
    for v in variants {
      let mod_keys = &v.modifiers;
      for mod_key in mod_keys {
        if !mod_index_table.contains_key(&mod_key) {
          mod_index_table.insert(mod_key.clone(), ModIndex(mod_index_counter));
          mod_index_counter += 1;
        }
      }
      for mod_key in& v.absorbing {
        if !mod_index_table.contains_key(&mod_key) {
          mod_index_table.insert(mod_key.clone(), ModIndex(mod_index_counter));
          mod_index_counter += 1;
        }
      }
    }
  }
  
  let mut key_definitions: HashMap<KeyCode, UMapperKeyDefinition> = HashMap::new();
  
  for m in &layout.mappings {
    let trigger = m.0;
    let variants = m.1;
    
    if variants.len() == 1 && all_modifiers(&variants[0].result) {
      let internal_modifiers = match mod_index_table.get(trigger) {
        None => vec![],
        Some(index) => vec![index.clone()]
      };
      
      let output_modifiers = to_modifiers(&variants[0].result);
      
      key_definitions.insert(*trigger, UMapperKeyDefinition::ModifierKey {
        internal_modifiers,
        output_modifiers
      });
    }
    else if variants.len() == 0 {
      match mod_index_table.get(trigger) {
        None => (),
        Some(index) => {
          key_definitions.insert(*trigger, UMapperKeyDefinition::ModifierKey {
            internal_modifiers: vec![index.clone()],
            output_modifiers: vec![]
          });
        }
      }
    }
    else {
      let mut umapper_variants: Vec<UMapperMapping> = Vec::new();
      
      for variant in variants {
        if variant.result.len() > 0 {
          let input_modifiers = variant.modifiers.iter().map(|k| mod_index_table.get(k).unwrap().clone()).collect();
          let absorbing_modifiers = variant.absorbing.iter().map(|k| mod_index_table.get(k).unwrap().clone()).collect();
          let output_modifiers = to_modifiers(&variant.result[0 .. variant.result.len()-1]);
          let action_key = variant.result.last().unwrap().clone();
          
          umapper_variants.push(UMapperMapping {
            input_modifiers,
            absorbing_modifiers,
            output_modifiers,
            action_key
          });
        }
      }
      
      key_definitions.insert(*trigger, UMapperKeyDefinition::ActionKey {
        mappings: umapper_variants
      });
    }
  }
  
  for entry in &mod_index_table {
    if !key_definitions.contains_key(entry.0) {
      key_definitions.insert(*entry.0, UMapperKeyDefinition::ModifierKey {
        internal_modifiers: vec![*entry.1],
        output_modifiers: match entry.0 {
          KeyCode::LEFTSHIFT => vec![OutputMod::LeftShift],
          KeyCode::RIGHTSHIFT => vec![OutputMod::RightShift],
          KeyCode::LEFTALT => vec![OutputMod::LeftAlt],
          KeyCode::RIGHTALT => vec![OutputMod::RightAlt],
          KeyCode::LEFTCTRL => vec![OutputMod::LeftCtrl],
          KeyCode::RIGHTCTRL => vec![OutputMod::RightCtrl],
          KeyCode::LEFTMETA => vec![OutputMod::LeftMeta],
          KeyCode::RIGHTMETA => vec![OutputMod::RightMeta],
          _ => vec![]
        }
      });
    }
  }
  
  UMapperLayout {
    key_definitions
  }
}

fn write_input_mod_mask(mods: &Vec<ModIndex>, sink: &mut dyn Write) -> std::io::Result<()> {
  if mods.is_empty() {
    sink.write("0".as_bytes())?;
  }
  else {
    for i in 0 .. mods.len() {
      sink.write(match mods[i].0 {
        0 => "MOD1_MASK",
        1 => "MOD2_MASK",
        2 => "MOD3_MASK",
        3 => "MOD4_MASK",
        4 => "MOD5_MASK",
        5 => "MOD6_MASK",
        6 => "MOD7_MASK",
        7 => "MOD8_MASK",
        _ => "???"
      }.as_bytes())?;
      if i < mods.len()-1 {
        sink.write("|".as_bytes())?;
      }
    }
  }
  Ok(())
}

fn write_output_mod_mask(mods: &Vec<OutputMod>, sink: &mut dyn Write) -> std::io::Result<()> {
  if mods.is_empty() {
    sink.write("0".as_bytes())?;
  }
  else {
    for i in 0 .. mods.len() {
      sink.write(match mods[i] {
        OutputMod::LeftShift => "LEFT_SHIFT_MASK",
        OutputMod::RightShift => "RIGHT_SHIFT_MASK",
        OutputMod::LeftAlt => "LEFT_ALT_MASK",
        OutputMod::RightAlt => "RIGHT_ALT_MASK",
        OutputMod::LeftCtrl => "LEFT_CTRL_MASK",
        OutputMod::RightCtrl => "RIGHT_CTRL_MASK",
        OutputMod::LeftMeta => "LEFT_META_MASK",
        OutputMod::RightMeta => "RIGHT_META_MASK",
      }.as_bytes())?;
      if i < mods.len()-1 {
        sink.write("|".as_bytes())?;
      }
    }
  }
  Ok(())
}

fn format_umapper_layout(key_names: &dyn Fn(&KeyCode) -> String, layout: &UMapperLayout, sink: &mut dyn Write) -> std::io::Result<()> {
  for kd in &layout.key_definitions {
    match &kd.1 {
      UMapperKeyDefinition::ActionKey { mappings } => {
        sink.write("static const struct mapping our_mappings_".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("[] = {\n".as_bytes())?;
        for m in mappings {
          sink.write("  { .from_modifiers = ".as_bytes())?;
          write_input_mod_mask(&m.input_modifiers, sink)?;
          sink.write(", .from_absorbing_modifiers = ".as_bytes())?;
          write_input_mod_mask(&m.absorbing_modifiers, sink)?;
          sink.write(", .to_modifiers = ".as_bytes())?;
          write_output_mod_mask(&m.output_modifiers, sink)?;
          sink.write(", .to_action = ".as_bytes())?;
          sink.write(key_names(&m.action_key).as_bytes())?;
          sink.write(" }\n".as_bytes())?;
        }
        sink.write("};\n".as_bytes())?;
        sink.write("\n".as_bytes())?;
      },
      _ => ()
    };
  }
  
  sink.write("\n".as_bytes())?;
  sink.write("static const struct key_definition our_key_definitions[] = {\n".as_bytes())?;
  for kd in &layout.key_definitions {
    match &kd.1 {
      UMapperKeyDefinition::ModifierKey { internal_modifiers, output_modifiers } => {
        sink.write("  [".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("] = ".as_bytes())?;
        sink.write("{ modifier_key_style, .modifier_key = { ".as_bytes())?;
        write_input_mod_mask(internal_modifiers, sink)?;
        sink.write(", ".as_bytes())?;
        write_output_mod_mask(output_modifiers, sink)?;
        sink.write(" } },\n".as_bytes())?;
      },
      _ => ()
    };
  }
  sink.write("\n".as_bytes())?;
  for kd in &layout.key_definitions {
    match &kd.1 {
      UMapperKeyDefinition::ActionKey { mappings } => {
        sink.write("  [".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("] = ".as_bytes())?;
        sink.write("{ action_key_style, .action_key = { .num_mappings = ".as_bytes())?;
        sink.write(mappings.len().to_string().as_bytes())?;
        sink.write(", .mappings = our_mappings_".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("} },\n".as_bytes())?;
      },
      _ => ()
    };
  }
  sink.write("};\n".as_bytes())?;
  
  Ok(())
}

pub fn format_layout(key_names: &dyn Fn(&KeyCode) -> String, layout: &Layout, sink: &mut dyn Write) -> std::io::Result<()> {
  format_umapper_layout(key_names, &build_umapper_layout(&arrange_by_hit_key(layout)), sink)
}

