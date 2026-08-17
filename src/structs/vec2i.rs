use super::macros::{*};
use super::Vec2;

#[derive(Default, Debug, Clone, Copy)]
pub struct Vec2i {
  pub x: i32,
  pub y: i32,
}

impl Vec2<i32> for Vec2i {
  #[inline(always)]
  fn zero() -> Self {
    Self { x: 0, y: 0 }
  }
  
  #[inline(always)]
  fn new(x: i32, y: i32) -> Self {
    Self { x, y }
  }
  
  //
  
  #[inline(always)]
  fn dot(&self, rhs: Self) -> i32 {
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

impl_op!(AddAssign, add_assign, Vec2i, Vec2i, |lhs: &mut Vec2i, rhs: Vec2i|{ lhs.x += rhs.x; lhs.y += rhs.y; });
impl_vec2_binary_op!(Vec2i, Add, add, +);
impl_vec2_binary_op!(Vec2i, Sub, sub, -);
