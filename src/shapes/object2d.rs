use crate::canvas::{Canvas, CanvasError};

pub enum DrawMethod {
  Bresenham,
  BresenhamMidPoint,
}

pub struct Object2DVariables {
  pub(crate) scale: (f32, f32),
  pub(crate) thickness: f32,
  pub(crate) draw_method: DrawMethod
}

impl Object2DVariables {
  pub fn new(scale: (f32, f32), thickness: f32) -> Self {
    Self{
      scale,
      thickness,
      ..Default::default()
    }
  }
}

impl Default for Object2DVariables {
  fn default() -> Self {
    Self{
      scale: (1.0, 1.0),
      thickness: 1.0,
      draw_method: DrawMethod::Bresenham
    }
  }
}

pub trait Object2D {
  fn draw(&self, canvas: &mut Canvas) -> Result<(), CanvasError>;
}
