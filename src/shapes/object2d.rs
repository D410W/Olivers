use crate::canvas::{Canvas, BorrowedCanvas};

pub struct Object2DVariables {}

impl Object2DVariables {
  pub fn new() -> Self {
    Self {
      ..Default::default()
    }
  }
}

impl Default for Object2DVariables {
  fn default() -> Self {
    Self {}
  }
}

pub trait Object2D {
  fn draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>);

  fn unsafe_draw<A: AsMut<[u32]>>(&self, canvas: &mut Canvas<A>);
}

pub trait Parallelize {
  fn parallelize(canvases: Vec<BorrowedCanvas>) -> Vec<Self> where Self: Sized;
}
