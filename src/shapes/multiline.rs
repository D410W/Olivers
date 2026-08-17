use super::{*};
use crate::canvas::{Canvas};
use crate::color::{RGBAColor};

pub struct Multiline {
  pub points: Vec<(i32, i32)>,
  pub wrap_around: bool,
  pub color: RGBAColor,
}

impl Multiline {
  pub fn new<A: AsRef<[(i32, i32)]>>(points: A, wrap_around: bool, color: RGBAColor) -> Self {
    Self{
      points: Vec::from(points.as_ref()),
      wrap_around,
      color,
    }
  }
  
  pub fn new_empty(wrap_around: bool, color: RGBAColor) -> Self {
    Self {
      points: Vec::new(),
      wrap_around,
      color,
    }
  }
  
  pub fn add_point(&mut self, point: (i32, i32)) {
    self.points.push(point)
  }
}

impl Object2D for Multiline {
  fn draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>) {
    let mut line = Line::new((0, 0), (0, 0), self.color);
    
    let len = self.points.len();
    let itr = if self.wrap_around { 0..len }
              else { 0..(len - 1) };
    
    for i in itr {
      line.start = self.points[i];
      line.end = self.points[(i+1) % len];
      line.draw(canvas);
    }
  }
  
  fn unsafe_draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>) {
    let mut line = Line::new((0, 0), (0, 0), self.color);
    
    let len = self.points.len();
    let itr = if self.wrap_around { 0..len }
              else { 0..(len - 1) };
    
    for i in itr {
      line.start = self.points[i];
      line.end = self.points[(i+1) % len];
      line.unsafe_draw(canvas);
    }
  }
}
