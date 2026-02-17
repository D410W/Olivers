use std::fs::File;
use std::io::{Write, BufWriter};

pub fn save_as_ppm(pixels: &[u32], p_width: usize, p_height: usize, save_path: &str) -> std::io::Result<()> {
  let header = format!("P6\n{} {}\n255\n", p_width, p_height);
  
  let f = File::create(save_path)?;
  let mut writer = BufWriter::new(f);
  writer.write_all(header.as_ref())?;
  
  let (mut r, mut b, mut g);
  for color in pixels.iter() {
    r = (color >> 8) as u8;
    g = (color >> 16) as u8;
    b = (color >> 24) as u8;
        
    writer.write_all(&[r, g, b])?;
  }

  Ok(())
}

pub fn save_as_bmp() {}

pub fn save_as_dds() {}
