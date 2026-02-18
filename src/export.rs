use std::fs::File;
use std::io::{Write, BufWriter};

use crate::canvas::Canvas;

pub fn save_as_ppm(canvas: &Canvas, save_path: &str) -> std::io::Result<()> {
  let header = format!("P6\n{} {}\n255\n", canvas.width, canvas.height);
  
  let f = File::create(save_path)?;
  let mut writer = BufWriter::new(f);
  writer.write_all(header.as_ref())?;
  
  let (mut r, mut b, mut g);
  for color in canvas.pixels.iter() {
    r = (color >> 8) as u8;
    g = (color >> 16) as u8;
    b = (color >> 24) as u8;
        
    writer.write_all(&[r, g, b])?;
  }

  Ok(())
}

pub fn save_as_bmp() {}

pub fn save_as_dds() {}
