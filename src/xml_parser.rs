use std::fs::File;
use std::path::Path;
use std::io::Read;
use std::iter::{*};

use crate::{ canvas };
use canvas::Canvas;

// enum XmlElementVariant {
//   Canvas,
//   Line,
//   Square,
//   Circle,
//   Polygon,
//   Rectangle,
//   Text,
// }

struct XmlElement {
//   variant: XmlElementVariant,
  
//   str_attrs: HashMap<String, String>,
//   float_attrs: HashMap<String, f32>,
//   int_attrs: HashMap<String, i32>,
  
//   children: Vec<XmlElement>,
}

enum ParserState {
  Content,
  Element,
}

pub fn render_xml<A: AsMut<[u32]>>(_canvas: Canvas<A>, file_path: impl AsRef<Path>) { // todo add return type with error
  // todo: get file type and throw errors if file not supported
  let mut file = File::open(file_path).unwrap();
  
  let mut contents = String::new();
  let _ = file.read_to_string(&mut contents);
  let contents: &str = contents.as_ref();
  
  let tokens = xml_tokenize(&contents);
  
  // let mut element_stack: Vec<XmlElement> = Vec::new();
  
  let length = tokens.len();
  let mut position = 0;
    
  let mut state = ParserState::Content;
  state = ParserState::Element;
  
  while position < length {
    match state {
      ParserState::Content => {
        // if *contents[position] == '<' {
        //   let (name, offset) = get_word(contents[(position + 1)..]);
        //   position += offset + 1;
          
        //   preprocessed.push("<".to_string());
        //   preprocessed.push(name);
          
        //   state = ParserState::Element;
        // } else {
          
        // }
      },
      ParserState::Element => {
        
      }
    }
    position += 1;
  }
  // '\n' -> ' '
  // '  ' -> ' '
}

pub fn xml_tokenize(contents: impl AsRef<str>) -> Vec<String> {
  let contents = contents.as_ref();
  let letters: Vec<char> = contents.chars().collect();
  
  let length = letters.len();
  let mut position = 0;
  
  let symbol_letters = "aáàäãâbcçćĉdeéèëẽêfghiíìïĩîjklmnñńǹoóòöôõpṕqrsśŝtuúùüũûvǘǜṽwxyzAÁÀÄÃÂBCÇĆĈDEÉÈËẼÊFGHIÍÌÏĨÎJKLMNÑŃǸOÓÒÖÔÕPṔQRSŚŜTUÚÙÜŨÛVǗǛṼWXYZ_";
  let spaces = " \n";
  let symbols = vec![
    "<!--",
    "</",
    "<",
    ">",
    "/>",
    "-->",
    "=",
  ];
  
  let mut tokens: Vec<String> = Vec::new();
  
  let mut state = ParserState::Content;
  
  while position < length {
    if letters[position] == '"' || // strings
       letters[position] == '\'' {
      let (s, offset) = get_string(&letters[position..]);
      position += offset;
      
      tokens.push(s);
    } else if spaces.contains(letters[position]) {
      position += 1;
    } else if let Some(symbol) = match_symbols(&symbols, &letters[position..]){
      tokens.push(symbol.clone());
      position += symbol.len();
      
      match symbol.as_ref() {
        "<" | "</" => { state = ParserState::Element; },
        ">" | "/>" => { state = ParserState::Content; },
        _ => (),
      }
    } else {
      let (name, offset);
      match state {
        ParserState::Element => {
          (name, offset) = get_word(&letters[(position)..], symbol_letters, false);
        },
        ParserState::Content => {
          (name, offset) = get_word(&letters[(position)..], spaces, true);
        },
      }
      tokens.push(name);
      position += offset;
    }
  }
  
  // removing comments
  let enter_comment = "<!--";
  let exit_comment = "-->";
  
  let mut is_comment = false;
  let mut position = 0;
  
  while position < tokens.len() {
    let t = &tokens[position];
    match is_comment {
      false => {
        if t == enter_comment {
          is_comment = true;
          tokens.remove(position);
        } else {
          position += 1;
        }
      },
      true => {
        if t == exit_comment {
          is_comment = false;
        }
        tokens.remove(position);
      },
    }
  }
  
  return tokens;
}

fn get_string(text: &[char]) -> (String, usize) {
  let delimeter = text[0]; // TODO
  let mut string = String::new();
  
  let mut pos = 1;
  let mut previous = '\0';
  
  while pos < text.len() {
    let c = text[pos];
    
    if (c == '\0') || (c == delimeter && previous != '\\') { break; }
    
    previous = c;
    if  c == '\\' { continue };
    
    string.push(c);
    
    pos += 1;
  }
  
  return (string.clone(), pos + 1);
}

fn get_word(text: &[char], letters: &str, exclude: bool) -> (String, usize) {
  let mut string = String::new();
  
  let mut pos = 0;
  while pos < text.len() {
    let c = text[pos];
    
    if c == '\0' { break; }
    if (!letters.contains(c) ^ exclude) && (string.len() != 0) { break; }
    string.push(c);
    
    pos += 1;
  }
  
  return (string.clone(), pos);
}

fn match_symbols(symbols: &Vec<&str>, text: &[char]) -> Option<String> {
  for s in symbols {
    let mut matches = true;
    for i in 0..s.len() {
      if text[i] == s.chars().nth(i).unwrap() { continue; }
      
      matches = false;
      break;
    }
    
    if matches { return Some(s.to_string()); }
  }
  
  return None;
}
