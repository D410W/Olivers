use super::{ Object2D, Object2DVariables, DrawMethod };
use crate::canvas::{Canvas, CanvasError};
use crate::color::{RGBAColor};

pub struct Line {
  object: Object2DVariables,
  
  start: (i32, i32),
  end: (i32, i32),
  color: RGBAColor,
}

impl Line {
  pub fn new(start: (i32, i32), end: (i32, i32), color: RGBAColor) -> Self {
    Self{
      object: Default::default(),
      start,
      end,
      color,
    }
  }
  
  pub fn new_spec(start: (i32, i32), end: (i32, i32), color: RGBAColor, scale: (f32, f32), thickness: f32) -> Self {
    Self{
      object: Object2DVariables::new(scale, thickness),
      start,
      end,
      color,
    }
  }
}

impl Object2D for Line {
  fn draw(&self, canvas: &mut Canvas) -> Result<(), CanvasError> {
    match self.object.draw_method {
      DrawMethod::Bresenham => {
        let dx = (self.end.0 - self.start.0).abs() as isize;
        let dy = (self.end.1 - self.start.1).abs() as isize;
        let sx: isize = if self.start.0 > self.end.0 { -1 } else { 1 };
        let sy: isize = if self.start.1 > self.end.1 { -1 } else { 1 };
        
        let vertical = dy > dx;
        
        let mut x = self.start.0 as isize;
        let mut y = self.start.1 as isize;
        
        if vertical {
          let mut d = (2*dx - dy) as isize;
          
          for _ in 0..=dy {
            canvas.safe_set_xy(x, y, self.color);
            
            if d > 0 {
              x += sx;
              d += 2 * (dx - dy);
            } else {
              d += 2 * dx;
            }
            
            y += sy;
          }
        } else {
          let mut d = (2*dy - dx) as isize;
          
          for _ in 0..=dx {
            canvas.safe_set_xy(x, y, self.color);
            
            if d > 0 {
              y += sy;
              d += 2 * (dy - dx);
            } else {
              d += 2 * dy;
            }
            
            x += sx;
          }
        }
      },
      _ => {} // todo
    }
    
    Ok(())
  }
}
