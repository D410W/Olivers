use crate::structs::{ Vec2, Vec2i };

#[derive(Default, Debug, Clone)]
pub struct BoundingBox2D {
  first: Vec2i,
  second: Vec2i,
}

impl BoundingBox2D {
  pub fn from_slice(points: &[Vec2i]) -> Self{
    let mut bb2d: Self = Default::default();
    
    for p in points {
      bb2d.add_point(p);
    }
    
    return bb2d;
  }
  
  //
  
  pub fn add_point(&mut self, point: &Vec2i) {
    self.first = self.first.get_min(point);
    self.second = self.first.get_max(point);
  }
}
