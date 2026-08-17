use std::ops::{Add, Mul, Neg};
use std::fmt::Debug;

pub trait Num {}

impl<T> Num for T
where T: Default + Debug + Clone + Copy + Add<T> + Mul<T> + Neg<Output = T> {}

pub trait Vec2<T> 
where T: Num {
  fn zero() -> Self;
  
  fn new(x: T, y: T) -> Self;
  
  //
  
  fn dot(&self, rhs: Self) -> T;
  
  fn orthogonal(&self) -> Self;
  
  fn get_min(&self, rhs: &Self) -> Self;
  fn get_max(&self, rhs: &Self) -> Self;
}
