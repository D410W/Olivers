use std::ops::{Div, Add, Mul, Index};
use std::io;

#[derive(Clone, Copy)]
pub struct RGBAColor {
  pub r: f32,
  pub g: f32,
  pub b: f32,
  pub a: f32,
}

// constructors

impl Default for RGBAColor {
  fn default() -> Self {
    Self{ r: 0., g: 0., b: 0., a: 1. }
  }
}

impl RGBAColor {
  pub fn new(r: i32, g: i32, b: i32, a: i32) -> Self {
    Self::newf(
      r as f32 / 255., 
      g as f32 / 255., 
      b as f32 / 255.,
      a as f32 / 255.
    )
  }
  
  pub fn newf(r: f32, g: f32, b: f32, a: f32) -> Self {
    Self{
      r: r.clamp(0., 1.),
      g: g.clamp(0., 1.),
      b: b.clamp(0., 1.),
      a: a.clamp(0., 1.)
    }
  }
  
  pub fn from_u32(color: u32) -> Self {
    let r = ((color >> 8 ) as u8) as f32 / 255.;
    let g = ((color >> 16) as u8) as f32 / 255.;
    let b = ((color >> 24) as u8) as f32 / 255.;
    let a = ((color >> 0 ) as u8) as f32 / 255.;
    
    return RGBAColor::newf(r, g, b, a);
  }
  
  // other funcs
  
  pub fn write<T: io::Write>(&self, stream: &mut T) -> io::Result<()> {
    write!(stream, "{} {} {}", (self.r * 255.) as i32, (self.g * 255.) as i32, (self.b * 255.) as i32)?;
    Ok(())
  }
  
  pub fn to_u32(&self) -> u32 {
    let r = ((self.r * 255.) as u8) as u32;
    let g = ((self.g * 255.) as u8) as u32;
    let b = ((self.b * 255.) as u8) as u32;
    let a = ((self.a * 255.) as u8) as u32;
    
    return b << 24 | g << 16 | r << 8 | a;
  }
  
  pub fn unsafe_add(&self, other: &Self) -> Self {
    Self{
      r: self.r + other.r,
      g: self.g + other.g,
      b: self.b + other.b,
      a: self.a + other.a,
    }
  }
}

// operadores //

impl Add<f32> for RGBAColor {
  type Output = Self;
  fn add(self, rhs: f32) -> Self {
    Self::newf(
      self.r + rhs,
      self.g + rhs,
      self.b + rhs,
      self.a
    )
  }
}
impl Add for RGBAColor {
  type Output = Self;
  fn add(self, rhs: RGBAColor) -> Self {
    Self::newf(
      self.r + rhs.r,
      self.g + rhs.g,
      self.b + rhs.b,
      self.a // todo
    )
  }
}

impl Mul<f32> for RGBAColor {
  type Output = Self;
  fn mul(self, rhs: f32) -> Self {
    Self::newf(
      self.r * rhs,
      self.g * rhs,
      self.b * rhs,
      self.a,
    )
  }
}
impl Mul for RGBAColor {
  type Output = Self;
  fn mul(self, rhs: Self) -> Self {
    Self{
      r: self.r * rhs.r,
      g: self.g * rhs.g,
      b: self.b * rhs.b,
      a: self.a // todo
    }
  }
}

impl Div<f32> for RGBAColor {
  type Output = Self;
  fn div(self, rhs: f32) -> Self {
    Self::newf(
      self.r / rhs,
      self.g / rhs,
      self.b / rhs,
      self.a
    )
  }
}
impl Div for RGBAColor {
  type Output = Self;
  fn div(self, rhs: Self) -> Self {
    Self::newf(
      self.r / rhs.r,
      self.g / rhs.g,
      self.b / rhs.b,
      self.a // todo
    )
  }
}

impl PartialEq for RGBAColor {
  fn eq(&self, other: &Self) -> bool {
    self.r == other.r && self.g == other.g && self.b == other.b && self.a == other.a
  }
}

impl Index<usize> for RGBAColor {
  type Output = f32;
  fn index(&self, i: usize) -> &f32 {
    match i {
      0 => &self.r,
      1 => &self.g,
      2 => &self.b,
      _ => &self.a
    }
  }
}
