use super::{*};
use crate::canvas::{ Canvas, BorrowedCanvas };
use crate::color::{ RGBAColor };
use crate::structs::{ BoundingBox2D, Vec2i, Vec2 };

#[derive(Clone)]
pub struct SolidTriangle {
  pub point0: Vec2i,
  pub point1: Vec2i,
  pub point2: Vec2i,
  pub bounding: BoundingBox2D,
  pub color: RGBAColor,
}

impl SolidTriangle {
  pub fn new(point0: Vec2i, point1: Vec2i, point2: Vec2i, color: RGBAColor) -> Self {
    Self{
      point0,
      point1,
      point2,
      bounding: BoundingBox2D::from_slice(&[point0, point1, point2]),
      color,
    }
  }
  
  pub fn new_empty(color: RGBAColor) -> Self {
    Self {
      point0: Vec2i::new(0, 0),
      point1: Vec2i::new(0, 0),
      point2: Vec2i::new(0, 0),
      bounding: Default::default(),
      color,
    }
  }
}

impl Object2D for SolidTriangle {
  fn draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>) {
    
  }
  
  fn unsafe_draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>) {
    
  }
}

impl Parallelize for SolidTriangle {
  fn parallelize(canvases: Vec<BorrowedCanvas>) -> Vec<Self> {
    let mut clones: Vec<Self> = Vec::new();
    
    for canvas in canvases {
      
    }
    
    return clones;
  }
}
