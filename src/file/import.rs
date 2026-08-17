use std::fs::File;
use std::path::{Path, PathBuf};
use std::io::{Write, BufWriter};

use crate::canvas::{Canvas, PixelBuffer, CanvasError};

pub fn load_ppm<A: PixelBuffer>(canvas: &Canvas<A>, save_path: impl AsRef<Path>) -> Vec<u32> {
  let header = format!("P6\n{} {}\n255\n", canvas.width, canvas.height);
  
  let f = File::create(save_path.as_ref())?;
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
