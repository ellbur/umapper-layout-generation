
// vim: shiftwidth=2

use crate::keys::Layout;
use crate::keys::KeyCode;
use std::collections::{HashMap, HashSet};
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
  
  UMapperLayout {
    key_definitions
  }
}

struct CLayout {
  mapping_groups: Vec<CMappingGroup>,
  definition_groups: Vec<CKeyDefinitionGroup>
}

struct CMappingGroup {
  key: KeyCode,
  mappings: Vec<CMapping>
}

struct CMapping {
  from_modifiers : Vec<ModIndex>,
  from_absorbing_modifiers : Vec<ModIndex>,
  to_modifiers : Vec<OutputMod>,
  to_action : KeyCode
}

struct CKeyDefinitionGroup {
  key: Option<KeyCode>,
  definition: CKeyDefinition
}

enum CKeyDefinition {
  ActionKey {
    num_mappings: u8,
    mapping_start_index: u8
  },
  ModifierKey {
    modifiers: Vec<ModIndex>,
    output_modifiers: Vec<OutputMod>
  }
}

fn make_c_layout(keys: &[Option<KeyCode>], umapper_layout: &UMapperLayout) -> CLayout {
  let mut mapping_groups: Vec<CMappingGroup> = Vec::new();
  let mut definition_groups: Vec<CKeyDefinitionGroup> = Vec::new();
  
  let mut mapping_index: u8 = 0;
  
  for k in keys {
    match k {
      None => {
        definition_groups.push(
          CKeyDefinitionGroup {
            key: *k,
            definition: CKeyDefinition::ModifierKey {
              modifiers: vec![],
              output_modifiers: vec![]
            }
          }
        );
      },
      Some(k) => {
        match umapper_layout.key_definitions.get(k) {
          None => {
            definition_groups.push(
              CKeyDefinitionGroup {
                key: Some(*k),
                definition: CKeyDefinition::ModifierKey {
                  modifiers: vec![],
                  output_modifiers: vec![]
                }
              }
            );
          },
          Some(kd) => {
            match kd {
              UMapperKeyDefinition::ActionKey { mappings: u_mappings } => {
                let mut mappings: Vec<CMapping> = Vec::new();
                let start_index = mapping_index;
                for u_mapping in u_mappings {
                  mappings.push(CMapping {
                    from_modifiers: u_mapping.input_modifiers.clone(),
                    from_absorbing_modifiers: u_mapping.absorbing_modifiers.clone(),
                    to_modifiers: u_mapping.output_modifiers.clone(),
                    to_action: u_mapping.action_key,
                  });
                }
                mapping_index += u_mappings.len() as u8;
                definition_groups.push(
                  CKeyDefinitionGroup {
                    key: Some(*k),
                    definition: CKeyDefinition::ActionKey {
                      num_mappings: u_mappings.len() as u8,
                      mapping_start_index: start_index as u8
                    }
                  }
                );
                mapping_groups.push(CMappingGroup {
                  key: *k,
                  mappings
                });
              },
              UMapperKeyDefinition::ModifierKey { internal_modifiers, output_modifiers } => {
                definition_groups.push(
                  CKeyDefinitionGroup {
                    key: Some(*k),
                    definition: CKeyDefinition::ModifierKey {
                      modifiers: internal_modifiers.clone(),
                      output_modifiers: output_modifiers.clone()
                    }
                  }
                );
              }
            }
          }
        }
      }
    };
  }
  
  CLayout {
    mapping_groups,
    definition_groups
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

fn format_c_layout(keys: &[Option<KeyCode>], key_names: &dyn Fn(&KeyCode) -> String, layout: &CLayout, sink: &mut dyn Write) -> std::io::Result<()> {
  sink.write("\n".as_bytes())?;
  sink.write("static const struct mapping our_mappings[] = {\n".as_bytes())?;
  for mg in &layout.mapping_groups {
    sink.write(format!("  // {}\n", key_names(&mg.key)).as_bytes())?;
    for m in &mg.mappings {
      sink.write("  { .from_modifiers = ".as_bytes())?;
      write_input_mod_mask(&m.from_modifiers, sink)?;
      sink.write(", .from_absorbing_modifiers = ".as_bytes())?;
      write_input_mod_mask(&m.from_absorbing_modifiers, sink)?;
      sink.write(", .to_modifiers = ".as_bytes())?;
      write_output_mod_mask(&m.to_modifiers, sink)?;
      sink.write(", .to_action = ".as_bytes())?;
      sink.write(key_names(&m.to_action).as_bytes())?;
      sink.write(" }\n".as_bytes())?;
    }
    sink.write("\n".as_bytes())?;
  }
  sink.write("};\n".as_bytes())?;
  sink.write("\n".as_bytes())?;
  
  Ok(())
}

fn format_umapper_layout(keys: &[Option<KeyCode>], key_names: &dyn Fn(&KeyCode) -> String, layout: &UMapperLayout, sink: &mut dyn Write) -> std::io::Result<()> {
  format_c_layout(keys, key_names, &make_c_layout(keys, layout), sink)
}

pub fn format_layout(keys: &[Option<KeyCode>], key_names: &dyn Fn(&KeyCode) -> String, layout: &Layout, sink: &mut dyn Write) -> std::io::Result<()> {
  format_umapper_layout(keys, key_names, &build_umapper_layout(&arrange_by_hit_key(layout)), sink)
}

