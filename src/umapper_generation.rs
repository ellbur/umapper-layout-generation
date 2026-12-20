
// vim: shiftwidth=2

use crate::keys::{Layout, Repeat};
use crate::keys::KeyCode;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::io::Write;

#[derive(Debug, Clone)]
struct Variant {
  modifiers: Vec<KeyCode>,
  result: Vec<KeyCode>,
  absorbing: Vec<KeyCode>,
  absorbing_except_next: Vec<KeyCode>,
  requires_fresh: Vec<KeyCode>,
  no_repeat: bool,
  orig_pos: usize
}

// "Disabled" releases the output at once so the host does not auto-repeat
// it. umapper does not send repeats of its own (timed events from the
// keyboard are not reliable), so a "Special" repeat is treated the same:
// the first press is sent, as totalmapper does, and the repeats are dropped.
fn is_no_repeat(repeat: &Repeat) -> bool {
  match repeat {
    Repeat::Normal => false,
    Repeat::Disabled => true,
    Repeat::Special { .. } => true
  }
}

#[derive(Debug, Clone)]
struct LayoutByHitKey {
  mappings: BTreeMap<KeyCode, Vec<Variant>>
}

fn arrange_by_hit_key(layout: &Layout) -> LayoutByHitKey {
  let mut working: BTreeMap<KeyCode, Vec<Variant>> = BTreeMap::new();
  
  for (pos, m) in layout.mappings.iter().enumerate() {
    let from = &m.from;
    
    let hit_key = from[from.len()-1].clone();
    
    let modifiers = from[0 .. from.len()-1].to_vec();
    let result = m.to.clone();
    
    let variant = Variant {
      modifiers,
      result,
      absorbing: m.absorbing.clone(),
      absorbing_except_next: m.absorbing_except_next.clone(),
      requires_fresh: m.requires_fresh.clone(),
      no_repeat: is_no_repeat(&m.repeat),
      orig_pos: pos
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

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Shape(i32);

#[derive(Debug, Clone, Copy)]
struct KeyWithShape {
  key: KeyCode,
  shape: Shape
}

#[derive(Debug, Clone)]
struct VariantByShape {
  modifiers: Vec<Shape>,
  absorbing: Vec<Shape>,
  absorbing_except_next: Vec<KeyCode>,
  requires_fresh: Vec<Shape>,
  no_repeat: bool,
  result: Vec<KeyCode>,
  orig_position: usize
}

#[derive(Debug, Clone)]
struct LayoutByShape {
  mappings: BTreeMap<KeyCode, Vec<VariantByShape>>,
  shape_modifiers: BTreeMap<Shape, Vec<KeyCode>>
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct ModifierOuter {
  variants: Vec<ModifierOuterVariant>
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct ModifierOuterVariant {
  other_modifiers: Vec<KeyCode>,
  self_absorbed: bool,
  self_requires_fresh: bool,
  absorbing_except_next: Vec<KeyCode>,
  no_repeat: bool,
  result: Vec<KeyCode>
}

fn build_modifier_outer_map(variants: &Vec<Variant>) -> BTreeMap<KeyCode, ModifierOuter> {
  let mut working_outer_map: BTreeMap<KeyCode, ModifierOuter> = BTreeMap::new();
  
  for variant in variants {
    let mut sorted_modifiers = variant.modifiers.clone();
    sorted_modifiers.sort();
    
    for modifier_i in 0 .. sorted_modifiers.len() {
      let modifier_key = sorted_modifiers[modifier_i];
      
      let mut other_modifiers: Vec<KeyCode> = Vec::new();
      for modifier_j in 0 .. sorted_modifiers.len() {
        if modifier_i != modifier_j {
          other_modifiers.push(sorted_modifiers[modifier_j]);
        }
      }
      
      let modifier_outer_variant = ModifierOuterVariant {
        other_modifiers,
        self_absorbed: variant.absorbing.contains(&modifier_key),
        self_requires_fresh: variant.requires_fresh.contains(&modifier_key),
        absorbing_except_next: variant.absorbing_except_next.clone(),
        no_repeat: variant.no_repeat,
        result: variant.result.clone()
      };
      
      match working_outer_map.get_mut(&modifier_key) {
        None => {working_outer_map.insert(modifier_key, ModifierOuter {
          variants: vec![modifier_outer_variant]
        });},
        Some(existing) => existing.variants.push(modifier_outer_variant)
      };
    }
  }
  
  for (_, modifier_outer) in &mut working_outer_map {
    modifier_outer.variants.sort();
  }
  
  working_outer_map
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct ShapeWithNewOuter {
  shape: Option<Shape>,
  new_outer: Option<ModifierOuter>
}

fn find_modifier_shapes(layout: &LayoutByHitKey) -> BTreeMap<KeyCode, Shape> {
  let mut working_modifier_shapes: BTreeMap<KeyCode, Shape> = BTreeMap::new();
  let mut working_all_modifiers: HashSet<KeyCode> = HashSet::new();
  
  for (_, variants) in &layout.mappings {
    let modifier_outer_map: BTreeMap<KeyCode, ModifierOuter> = build_modifier_outer_map(variants);
    for (modifier, _) in &modifier_outer_map {
      working_all_modifiers.insert(*modifier);
    }
    
    let mut shape_with_outer_map: BTreeMap<ShapeWithNewOuter, Vec<KeyCode>> = BTreeMap::new();
    for modifier in &working_all_modifiers {
      let shape: Option<Shape> = working_modifier_shapes.get(modifier).cloned();
      let outer: Option<ModifierOuter> = modifier_outer_map.get(modifier).cloned();
      let shape_with_new_outer = ShapeWithNewOuter { shape, new_outer: outer };
      match shape_with_outer_map.get_mut(&shape_with_new_outer) {
        None => {shape_with_outer_map.insert(shape_with_new_outer, vec![*modifier]);},
        Some(existing) => existing.push(*modifier)
      }
    }
    
    working_modifier_shapes.clear();
    let mut shape_counter: i32 = 0;
    for (_, modifiers) in &shape_with_outer_map {
      let shape = Shape(shape_counter);
      shape_counter += 1;
      for modifier in modifiers {
        working_modifier_shapes.insert(*modifier, shape);
      }
    }
  }
  
  working_modifier_shapes
}

fn to_shapes(modifier_shapes: &BTreeMap<KeyCode, Shape>, keys: &Vec<KeyCode>) -> Vec<Shape> {
  let mut res: Vec<Shape> = Vec::new();
  for k in keys {
    match modifier_shapes.get(k) {
      None => (),
      Some(s) => {
        if !res.contains(s) {
          res.push(*s);
        }
      }
    }
  }
  res
}

fn arrange_by_shape(layout: &LayoutByHitKey) -> LayoutByShape {
  let modifier_shapes = find_modifier_shapes(layout);
  
  let mut shape_modifiers: BTreeMap<Shape, Vec<KeyCode>> = BTreeMap::new();
  for (modifier, shape) in &modifier_shapes {
    match shape_modifiers.get_mut(shape) {
      None => {shape_modifiers.insert(*shape, vec![*modifier]);},
      Some(existing) => existing.push(*modifier)
    }
  }
  
  let mut mappings: BTreeMap<KeyCode, Vec<VariantByShape>> = BTreeMap::new();
  
  for (k, vs) in layout.mappings.iter() {
    let mut out_variants: Vec<VariantByShape> = Vec::new();
    for v in vs {
      let mut out_modifiers = Vec::new();
      for m in &v.modifiers {
        match modifier_shapes.get(m) {
          None => (),
          Some(s) => {
            if !out_modifiers.contains(s) {
              out_modifiers.push(*s);
            }
          }
        }
      }
      
      out_modifiers.sort();
      
      let mut exists: bool = false;
      for v2 in &out_variants {
        if v2.modifiers == out_modifiers {
          exists = true;
          break;
        }
      }
      
      let out_absorbing = to_shapes(&modifier_shapes, &v.absorbing);
      let out_requires_fresh = to_shapes(&modifier_shapes, &v.requires_fresh);
      
      if !exists {
        out_variants.push(VariantByShape {
          modifiers: out_modifiers,
          absorbing: out_absorbing,
          absorbing_except_next: v.absorbing_except_next.clone(),
          requires_fresh: out_requires_fresh,
          no_repeat: v.no_repeat,
          result: v.result.clone(),
          orig_position: v.orig_pos
        });
      }
    }
    mappings.insert(*k, out_variants);
  }
  
  LayoutByShape {
    mappings,
    shape_modifiers
  }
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

#[derive(Debug)]
struct UMapperMapping {
  input_modifiers: Vec<ModIndex>,
  absorbing_modifiers: Vec<ModIndex>,
  requires_fresh_modifiers: Vec<ModIndex>,
  except_next: Vec<KeyCode>,
  no_repeat: bool,
  output_modifiers: Vec<OutputMod>,
  action_key: KeyCode,
  orig_pos: usize
}

#[derive(Debug)]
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
  key_definitions: BTreeMap<KeyCode, UMapperKeyDefinition>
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

fn stable_partial_sort<T, F>(data: &mut Vec<T>, partial_cmp: F)
where
  F: Fn(&T, &T) -> Option<std::cmp::Ordering>,
{
  use std::cmp::Ordering;

  let mut indices: Vec<usize> = (0..data.len()).collect();

  indices.sort_by(|&i, &j| {
    match partial_cmp(&data[i], &data[j]) {
      Some(Ordering::Equal) | None => i.cmp(&j),
      Some(ord) => ord,
    }
  });

  // Permute data in-place according to sorted indices
  let result: Vec<T> = indices.into_iter().map(|i| {
    // Safety: we replace each slot with a placeholder — use unsafe or a workaround
    unsafe { std::ptr::read(&data[i]) }
  }).collect();

  // Prevent double-drop: overwrite original without dropping
  unsafe {
    data.set_len(0);
  }
  *data = result;
}

fn all_in(m1: &Vec<ModIndex>, m2: &Vec<ModIndex>) -> bool {
  for m in m1 {
    if !m2.contains(m) {
      return false;
    }
  }
  return true;
}

fn set_partial_comp(m1: &Vec<ModIndex>, m2: &Vec<ModIndex>) -> Option<std::cmp::Ordering> {
  if all_in(m1, m2) {
    if all_in(m2, m1) {
      Some(Ordering::Equal)
    }
    else {
      Some(Ordering::Less)
    }
  }
  else if all_in(m2, m1) {
    Some(Ordering::Greater)
  }
  else {
    None
  }
}

fn build_umapper_layout(layout: &LayoutByShape) -> UMapperLayout {
  let mut mod_shape_table = BTreeMap::new();
  for s in &layout.shape_modifiers {
    for k in s.1 {
      mod_shape_table.insert(k, s.0);
    }
  }
  
  let mut mod_index_table: BTreeMap<Shape, ModIndex> = BTreeMap::new();
  let mut mod_index_counter: i32 = 0;
  
  for m in &layout.mappings {
    let variants = m.1;
    for v in variants {
      let mod_keys = &v.modifiers;
      for mod_shape in mod_keys {
        if !mod_index_table.contains_key(&mod_shape) {
          mod_index_table.insert(mod_shape.clone(), ModIndex(mod_index_counter));
          mod_index_counter += 1;
        }
      }
      for mod_key in v.absorbing.iter().chain(v.requires_fresh.iter()) {
        if !mod_index_table.contains_key(&mod_key) {
          mod_index_table.insert(mod_key.clone(), ModIndex(mod_index_counter));
          mod_index_counter += 1;
        }
      }
    }
  }
  
  let mut key_definitions: BTreeMap<KeyCode, UMapperKeyDefinition> = BTreeMap::new();
  
  for m in &layout.mappings {
    let trigger = m.0;
    let variants = m.1;
    
    if variants.len() == 1 && all_modifiers(&variants[0].result) {
      let internal_modifiers =
        match mod_shape_table.get(trigger) {
          None => vec![],
          Some(shape) => match mod_index_table.get(*shape) {
            None => vec![],
            Some(index) => vec![index.clone()]
          }
        };
      
      let output_modifiers = to_modifiers(&variants[0].result);
      
      key_definitions.insert(*trigger, UMapperKeyDefinition::ModifierKey {
        internal_modifiers,
        output_modifiers
      });
    }
    else if variants.len() == 0 {
      let internal_modifiers =
        match mod_shape_table.get(trigger) {
          None => vec![],
          Some(shape) => match mod_index_table.get(*shape) {
            None => vec![],
            Some(index) => vec![index.clone()]
          }
        };
      
      key_definitions.insert(*trigger, UMapperKeyDefinition::ModifierKey {
        internal_modifiers,
        output_modifiers: vec![]
      });
    }
    else {
      let mut umapper_variants: Vec<UMapperMapping> = Vec::new();
      
      for variant in variants {
        if variant.result.len() > 0 {
          let input_modifiers = variant.modifiers.iter().map(|k| mod_index_table.get(k).unwrap().clone()).collect();
          let absorbing_modifiers = variant.absorbing.iter().map(|k| mod_index_table.get(k).unwrap().clone()).collect();
          let requires_fresh_modifiers = variant.requires_fresh.iter().map(|k| mod_index_table.get(k).unwrap().clone()).collect();
          let output_modifiers = to_modifiers(&variant.result[0 .. variant.result.len()-1]);
          let action_key = variant.result.last().unwrap().clone();
          
          umapper_variants.push(UMapperMapping {
            input_modifiers,
            absorbing_modifiers,
            requires_fresh_modifiers,
            except_next: variant.absorbing_except_next.clone(),
            no_repeat: variant.no_repeat,
            output_modifiers,
            action_key,
            orig_pos: variant.orig_position
          });
        }
      }
      
      // If there's no unmodified variant, add a default mapping from key to itself
      let has_unmodified = umapper_variants.iter().any(|m| m.input_modifiers.is_empty());
      if !has_unmodified {
        umapper_variants.push(UMapperMapping {
          input_modifiers: vec![],
          absorbing_modifiers: vec![],
          requires_fresh_modifiers: vec![],
          except_next: vec![],
          no_repeat: false,
          output_modifiers: vec![],
          action_key: *trigger,
          orig_pos: 1000*1000*1000
        });
      }

      umapper_variants.sort_by_key(|v| -(v.orig_pos as i32));
      stable_partial_sort(&mut umapper_variants, |v1, v2| {
        set_partial_comp(&v1.input_modifiers, &v2.input_modifiers).map(|o| o.reverse())
      });

      key_definitions.insert(*trigger, UMapperKeyDefinition::ActionKey {
        mappings: umapper_variants
      });
    }
  }
  
  for entry in &mod_index_table {
    for kk in layout.shape_modifiers.get(entry.0) {
      for k in kk {
        if !key_definitions.contains_key(k) {
          key_definitions.insert(*k, UMapperKeyDefinition::ModifierKey {
            internal_modifiers: vec![*entry.1],
            output_modifiers: match k {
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
  let mut start_end_table: BTreeMap<KeyCode, (usize, usize)> = BTreeMap::new();
  
  let mut mappings_counter: usize = 0;
  
  // Keys listed by absorbing except_next, which mappings refer to by range
  let mut except_next_keys: Vec<KeyCode> = Vec::new();

  sink.write("#include \"layout-definitions.h\"\n\n".as_bytes())?;

  sink.write("const __flash struct mapping our_mappings[] = {\n".as_bytes())?;
  for kd in &layout.key_definitions {
    match &kd.1 {
      UMapperKeyDefinition::ActionKey { mappings } => {
        let mappings_start = mappings_counter;
        let mappings_end = mappings_counter + mappings.len();
        start_end_table.insert(*kd.0, (mappings_start, mappings_end));
        
        sink.write("  // ".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("  ".as_bytes())?;
        sink.write(mappings_start.to_string().as_bytes())?;
        sink.write("  ".as_bytes())?;
        sink.write(mappings_end.to_string().as_bytes())?;
        sink.write("\n".as_bytes())?;
        for m in mappings {
          sink.write("  { .from_modifiers = ".as_bytes())?;
          write_input_mod_mask(&m.input_modifiers, sink)?;
          sink.write(", .from_absorbing_modifiers = ".as_bytes())?;
          write_input_mod_mask(&m.absorbing_modifiers, sink)?;
          if !m.requires_fresh_modifiers.is_empty() {
            sink.write(", .requires_fresh_modifiers = ".as_bytes())?;
            write_input_mod_mask(&m.requires_fresh_modifiers, sink)?;
          }
          sink.write(", .to_modifiers = ".as_bytes())?;
          write_output_mod_mask(&m.output_modifiers, sink)?;
          sink.write(", .to_action = ".as_bytes())?;
          sink.write(key_names(&m.action_key).as_bytes())?;
          if m.no_repeat {
            sink.write(", .flags = MAPPING_NO_REPEAT".as_bytes())?;
          }
          if !m.except_next.is_empty() && !m.absorbing_modifiers.is_empty() {
            let start = match except_next_keys.windows(m.except_next.len()).position(|w| w == &m.except_next[..]) {
              Some(start) => start,
              None => {
                except_next_keys.extend(&m.except_next);
                except_next_keys.len() - m.except_next.len()
              }
            };
            sink.write(format!(", .except_next_start = {}, .except_next_count = {}", start, m.except_next.len()).as_bytes())?;
          }
          sink.write(" },\n".as_bytes())?;
          
          mappings_counter += 1;
        }
      },
      _ => ()
    };
  }
  sink.write("};\n".as_bytes())?;
  sink.write("\n".as_bytes())?;
  
  sink.write("const __flash key_code our_except_next_keys[] = {\n".as_bytes())?;
  if except_next_keys.is_empty() {
    // C does not allow an empty array
    sink.write("  KC_NO\n".as_bytes())?;
  }
  for k in &except_next_keys {
    sink.write("  ".as_bytes())?;
    sink.write(key_names(k).as_bytes())?;
    sink.write(",\n".as_bytes())?;
  }
  sink.write("};\n".as_bytes())?;
  
  sink.write("\n".as_bytes())?;
  sink.write("const __flash struct key_definition our_key_definitions[] = {\n".as_bytes())?;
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
      UMapperKeyDefinition::ActionKey { mappings: _ } => {
        let (mappings_start, mappings_end) = start_end_table.get(kd.0).unwrap();
        
        sink.write("  [".as_bytes())?;
        sink.write(key_names(kd.0).as_bytes())?;
        sink.write("] = ".as_bytes())?;
        sink.write("{ action_key_style, .action_key = { .mappings_start = ".as_bytes())?;
        sink.write(mappings_start.to_string().as_bytes())?;
        sink.write(", .mappings_end = ".as_bytes())?;
        sink.write(mappings_end.to_string().as_bytes())?;
        sink.write(" } },\n".as_bytes())?;
      },
      _ => ()
    };
  }
  sink.write("};\n\n".as_bytes())?;
  
  sink.write("const uint8_t our_num_keys = (sizeof our_key_definitions)/(sizeof our_key_definitions[0]);\n".as_bytes())?;
  
  Ok(())
}

fn check_umapper_layout(key_names: &dyn Fn(&KeyCode) -> Option<String>, layout: &UMapperLayout) -> Result<(), String> {
  let mut missing: Vec<KeyCode> = Vec::new();
  let mut note_key = |k: &KeyCode| {
    if key_names(k).is_none() && !missing.contains(k) {
      missing.push(*k);
    }
  };
  let mut max_mod_index: i32 = -1;
  for (k, kd) in &layout.key_definitions {
    note_key(k);
    match kd {
      UMapperKeyDefinition::ActionKey { mappings } => {
        for m in mappings {
          note_key(&m.action_key);
          for e in &m.except_next {
            note_key(e);
          }
          for i in m.input_modifiers.iter().chain(m.absorbing_modifiers.iter()).chain(m.requires_fresh_modifiers.iter()) {
            max_mod_index = max_mod_index.max(i.0);
          }
        }
      },
      UMapperKeyDefinition::ModifierKey { internal_modifiers, .. } => {
        for i in internal_modifiers {
          max_mod_index = max_mod_index.max(i.0);
        }
      }
    }
  }
  if !missing.is_empty() {
    return Err(format!("No QMK keycode for {:?}", missing));
  }
  if max_mod_index >= 8 {
    return Err(format!("The layout needs {} internal modifiers, but umapper supports at most 8", max_mod_index + 1));
  }
  Ok(())
}

pub fn format_layout(key_names: &dyn Fn(&KeyCode) -> Option<String>, layout: &Layout, sink: &mut dyn Write) -> Result<(), String> {
  let umapper_layout = build_umapper_layout(&arrange_by_shape(&arrange_by_hit_key(layout)));
  check_umapper_layout(key_names, &umapper_layout)?;
  let key_names = |k: &KeyCode| key_names(k).unwrap();
  format_umapper_layout(&key_names, &umapper_layout, sink).map_err(|e| format!("Error writing: {}", e))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::keys::{Layout, Mapping, Repeat};

  #[test]
  fn test_shift_space_to_rightalt_n() {
    // Create a layout with only Shift+Space -> RightAlt+N
    let layout = Layout {
      mappings: vec![
        Mapping {
          from: vec![KeyCode::LEFTSHIFT, KeyCode::SPACE],
          to: vec![KeyCode::RIGHTALT, KeyCode::N],
          ..Default::default()
        }
      ]
    };

    let umapper_layout = build_umapper_layout(&arrange_by_shape(&arrange_by_hit_key(&layout)));

    // Space should be an ActionKey
    let space_def = umapper_layout.key_definitions.get(&KeyCode::SPACE).unwrap();
    match space_def {
      UMapperKeyDefinition::ActionKey { mappings } => {
        // Should have 2 mappings: Shift+Space and default Space
        assert_eq!(mappings.len(), 2);

        // First mapping (more specific): Shift+Space -> RightAlt+N
        assert!(!mappings[0].input_modifiers.is_empty());
        assert_eq!(mappings[0].action_key, KeyCode::N);
        assert!(mappings[0].output_modifiers.iter().any(|m| matches!(m, OutputMod::RightAlt)));

        // Second mapping (default): Space -> Space
        assert!(mappings[1].input_modifiers.is_empty());
        assert_eq!(mappings[1].action_key, KeyCode::SPACE);
        assert!(mappings[1].output_modifiers.is_empty());
      },
      _ => panic!("Expected ActionKey for SPACE")
    }
  }

  fn generate(layout_json: &str) -> String {
    let fancy = crate::layout_parsing_formatting::parse_layout_from_json(&serde_json::from_str(layout_json).unwrap()).unwrap();
    let layout = crate::fancy_layout_interpreting::convert(&fancy).unwrap();
    let mut out: Vec<u8> = Vec::new();
    format_layout(&crate::qmk_names::key_names, &layout, &mut out).unwrap();
    String::from_utf8(out).unwrap()
  }

  #[test]
  fn test_latest_schema_features() {
    let c = generate(r#"{
      "mappings": [
        { "from": "LEFTSHIFT", "to": "@shift" },
        { "from": "RIGHTSHIFT", "to": "@shift" },
        { "from": "TAB", "to": "@movement" },
        { "from": ["@shift", "W"], "to": ["@shift", "COMMA"], "absorbing": {"modifiers": "@shift", "except_next": "E"}, "repeat": "Disabled" },
        { "from": ["@movement", "SPACE"], "to": "ENTER", "requires_fresh": "@movement" },
        { "from": "J", "to": "H", "repeat": {"Special": {"keys": "F21", "delay_ms": 180, "interval_ms": 30}} }
      ]
    }"#);
    assert!(c.contains(".to_action = KC_COMMA, .flags = MAPPING_NO_REPEAT, .except_next_start = 0, .except_next_count = 1 }"), "{}", c);
    assert!(c.contains("const __flash key_code our_except_next_keys[] = {\n  KC_E,\n};"), "{}", c);
    assert!(c.contains(".requires_fresh_modifiers = MOD"), "{}", c);
    assert!(c.contains(".to_action = KC_H, .flags = MAPPING_NO_REPEAT }"), "{}", c);
  }

  #[test]
  fn test_missing_qmk_name() {
    let fancy = crate::layout_parsing_formatting::parse_layout_from_json(&serde_json::from_str(r#"{ "mappings": [ { "from": "A", "to": "BRIGHTNESSUP" } ] }"#).unwrap()).unwrap();
    let layout = crate::fancy_layout_interpreting::convert(&fancy).unwrap();
    let mut out: Vec<u8> = Vec::new();
    assert!(format_layout(&crate::qmk_names::key_names, &layout, &mut out).is_err());
  }

  #[test]
  fn test_super_dvorak_generates() {
    let c = generate(include_str!("../test-layouts/super-dvorak.json"));
    assert!(!c.contains("???"));
  }
}

