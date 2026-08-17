use super::macros::{*};
use super::Vec2;

#[derive(Default, Debug, Clone, Copy)]
pub struct Vec2f {
  pub x: f32,
  pub y: f32,
}

impl Vec2<f32> for Vec2f {
  #[inline(always)]
  fn zero() -> Self {
    Self { x: 0.0, y: 0.0 }
  }
  
  #[inline(always)]
  fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }
  
  //
  
  #[inline(always)]
  fn dot(&self, rhs: Self) -> f32 {
    self.x * rhs.x + self.y * rhs.y
  }
  
  #[inline(always)]
  fn orthogonal(&self) -> Self {
    Self { x: -self.y, y: self.x }
  }
  
  #[inline(always)]
  fn get_min(&self, rhs: &Self) -> Self {
    Self { x: self.x.min(rhs.x), y: self.y.min(rhs.y) }
  }
  #[inline(always)]
  fn get_max(&self, rhs: &Self) -> Self {
    Self { x: self.x.max(rhs.x), y: self.y.max(rhs.y) }
  }
}

impl_op!(AddAssign, add_assign, Vec2f, Vec2f, |lhs: &mut Vec2f, rhs: Vec2f|{ lhs.x += rhs.x; lhs.y += rhs.y; });
impl_vec2_binary_op!(Vec2f, Add, add, +);
impl_vec2_binary_op!(Vec2f, Sub, sub, -);
