use std::{fmt, error};
use std::path::PathBuf;

use crate::color::RGBAColor;

#[derive(Debug)]
pub enum CanvasError {
  DimensionsMismatch{len: usize, width: usize, height: usize},
  ExportFailure{path: PathBuf, io_error: std::io::Error},
}

impl fmt::Display for CanvasError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CanvasError::DimensionsMismatch{len, width, height} => write!(f,
        "Slice passed to Canvas::from_slice has lenght {len}, which should've been equal to width ({width}) * height ({height})."
      ),
      CanvasError::ExportFailure{path, io_error} => write!(f,
        "Failed to export to desired path: '{}' with io error: '{}'. Check path existence and permissions.",
        path.display(),
        io_error,
      ),
    }
  }
}

impl error::Error for CanvasError {}

pub struct Canvas<'a> {
  pub(crate) pixels: &'a mut [u32],
  pub(crate) width: usize,
  pub(crate) height: usize,
}

// pub type OwnedCanvas = Canvas<Vec<u32>>;
// pub type BorrowedCanvas<'a> = Canvas<&'a mut [u32]>;

// impl<P: AsMut<[u32]>> Canvas<P> {
//     pub fn clear(&mut self, color: u32) {
//         self.pixels.as_mut().fill(color);
//     }
// } // TODO implement this

impl<'a> Canvas<'a> {
  pub fn from_slice(slice: &'a mut [u32], width: usize, height: usize) -> Result<Canvas<'a>, CanvasError> {
    if slice.len() != width * height {
      return Err(CanvasError::DimensionsMismatch{ len: slice.len(), width, height });
    }
    
    Ok(Canvas{
      pixels: slice,
      width,
      height,
    })
  }

  pub fn split_rows<'new>(self: &'new mut Canvas<'a>, lines_per_row: usize) -> Vec<Canvas<'new>> where
    'a: 'new {
    let rows = self.pixels
      .chunks_mut(lines_per_row * self.width)
      .map(|slice| Canvas::<'new>{
        width: self.width,
        height: slice.len() / self.width,
        pixels: slice,
      })
      .collect();
    
    return rows;
  }
  
  pub fn get(&self, idx: usize) -> u32 {
    self.pixels[idx]
  }
  
  pub fn set(&mut self, idx: usize, color: RGBAColor) {
    self.pixels[idx] = color.to_u32();
  }
  
  pub fn set_xy(&mut self, x: usize, y: usize, color: RGBAColor) {
    self.pixels[y * self.width + x] = color.to_u32();
  }
  pub fn safe_set_xy(&mut self, x: isize, y: isize, color: RGBAColor) -> bool {
    self.safe_set_xy_u32(x, y, color.to_u32())
  }
  pub fn safe_set_xy_u32(&mut self, x: isize, y: isize, color: u32) -> bool {
    if x >= 0 && y >= 0 {
      let x = x as usize;
      let y = y as usize;
      
      if x < self.width && y < self.height {
        self.pixels[y * self.width + x] = color;
        return true;
      }
    }
    
    return false;
  }
}
