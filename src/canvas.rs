pub struct Canvas<'a> {
  pub(crate) pixels: Option<&'a mut [u32]>,
  pub(crate) width: usize,
  pub(crate) height: usize,
}

impl<'a> Canvas<'a> {
  pub fn has_pixels(&self) -> bool {
    self.pixels.is_some()
  }
  pub fn split_rows(&mut self, lines_per_row: usize) -> Option< Vec<Canvas<'a>> > {
    if !self.has_pixels() { return None; }
    
    let mut pixels = self.pixels.take().unwrap();
    let rows = pixels
      .chunks_mut(lines_per_row * self.width)
      .map(|slice| Canvas{
        width: self.width,
        height: slice.len() / self.width,
        pixels: Some(slice),
      })
      .collect();
    
    return Some(rows);
  }
}
