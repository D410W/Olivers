use std::{fmt, error};
use std::path::PathBuf;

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
}
