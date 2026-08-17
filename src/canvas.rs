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

pub struct Canvas<A> {
  pub(crate) pixels: A,
  pub(crate) width: usize,
  pub(crate) height: usize,
  pub(crate) start_x: usize,
  pub(crate) start_y: usize,
}

pub type OwnedCanvas = Canvas<Vec<u32>>;
pub type BorrowedCanvas<'a> = Canvas<&'a mut [u32]>;

pub type CanvasView<'a> = Canvas<&'a [u32]>;

impl<A: AsMut<[u32]>> Canvas<A> {
  pub fn clear(&mut self) {
    self.pixels.as_mut().fill(0);
  }
  pub fn fill(&mut self, color: RGBAColor) {
    self.pixels.as_mut().fill(color.to_u32());
  }
  pub fn fill_rgba(&mut self, color: RGBAColor) {
    self.pixels.as_mut().fill(color.to_u32());
  }
  // setters //
  pub fn set(&mut self, idx: usize, color: RGBAColor) {
    self.pixels.as_mut()[idx] = color.to_u32();
  }
  
  pub fn set_xy(&mut self, x: usize, y: usize, color: RGBAColor) {
    self.pixels.as_mut()[y * self.width + x] = color.to_u32();
  }

  pub fn safe_set_xy(&mut self, x: isize, y: isize, color: RGBAColor) -> bool {
    if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize { return false; }
    self.set_xy(x as usize, y as usize, color);
    return true;
  }
}

impl<A: AsRef<[u32]>> Canvas<A> {
  // getters //
  pub fn get(&self, idx: usize) -> u32 {
    self.pixels.as_ref()[idx]
  }

  pub fn get_xy(&self, x: usize, y: usize) -> u32 {
    self.pixels.as_ref()[y * self.width + x]
  }
  //
  pub fn safe_get_xy(&self, x: isize, y: isize) -> Option<u32> {
    if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize { return None; }
    Some(self.get_xy(x as usize, y as usize))
  }
  //
  
  // other methods
  pub fn as_view<'a>(self: &'a Self) -> CanvasView<'a> {
    Canvas {
      pixels: self.pixels.as_ref(),
      width: self.width,
      height: self.height,
      start_x: self.start_x,
      start_y: self.start_y,
    }
  }
}

impl OwnedCanvas {
  pub fn new(width: usize, height: usize) -> Self {
    Self {
      pixels: Vec::with_capacity(width * height),
      width,
      height,
      start_x: 0,
      start_y: 0,
    }
  }
}

impl<'a> BorrowedCanvas<'a> {
  pub fn from_slice(slice: &'a mut [u32], width: usize, height: usize) -> Result<BorrowedCanvas<'a>, CanvasError> {
    if slice.len() != width * height {
      return Err(CanvasError::DimensionsMismatch{ len: slice.len(), width, height });
    }
    
    Ok(BorrowedCanvas{
      pixels: slice,
      width,
      height,
      start_x: 0,
      start_y: 0,
    })
  }

  pub fn split_rows<'new>(self: &'new mut BorrowedCanvas<'a>, lines_per_row: usize) -> Vec<BorrowedCanvas<'new>>
  where 'a: 'new {
    let mut rows: Vec<BorrowedCanvas<'new>> = Vec::new();
    
    let mut counter = 0;
    for slice in self.pixels.chunks_mut(lines_per_row * self.width) {
      rows.push(BorrowedCanvas::<'new>{
        width: self.width,
        height: slice.len() / self.width,
        pixels: slice,
        start_x: 0,
        start_y: counter * lines_per_row,
      });
      
      counter += 1;
    }
    
    return rows;
  }
}
