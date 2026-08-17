use crate::color::RGBAColor;
use crate::canvas::{ Canvas };

pub trait Filter {
  fn filter_function(&self, pos: (usize, usize), canvas: &Canvas<&[u32]>) -> RGBAColor;
  
  fn apply_filter<A, B>(&self, origin: &Canvas<A>, destination: &mut Canvas<B>)
  where
    A: AsRef<[u32]>,
    B: AsMut<[u32]>,
  {
    let view = origin.as_view();
    for i in 0..origin.height {
      for j in 0..origin.width {
        destination.set_xy(j, i, self.filter_function((j, i), &view));
      }
    }
  }
}

// AnyFilter

pub struct AnyFilter<F> {
  filter: F,
}

impl<F> AnyFilter<F> {
  pub fn new(filter: F) -> Self {
    Self {
      filter,
    }
  }
}

impl<F> Filter for AnyFilter<F>
where
  F: Fn((usize, usize), &Canvas<&[u32]>) -> RGBAColor,
{
  fn filter_function(&self, pos: (usize, usize), canvas: &Canvas<&[u32]>) -> RGBAColor {
    (self.filter)(pos, canvas)
  }
}
