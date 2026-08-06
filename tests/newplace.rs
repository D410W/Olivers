use olivers::{canvas, shapes_funcs, shapes, export, color};
use shapes::{Line, Object2D};
use color::RGBAColor;
use shapes_funcs::{*};

#[test]
fn line() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  let FOREGROUND_COLOR = RGBAColor::new(255, 255, 255, 255);
  
  let col1 = RGBAColor::new(0,   0, 255, 255);
  let col2 = RGBAColor::new(0, 255, 255, 255);
  
  let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
  for y in 0..HEIGHT {
    for x in 0..WIDTH {
      let u = (x as f32 / WIDTH as f32);
      let interp = col1 * (1.0 - u) + col2 * u;
      canvas.set_xy(x, y, interp);
    }
  }
  
  let line1 = Line::new((0, 0), (WIDTH as i32 -1, HEIGHT as i32 -1), FOREGROUND_COLOR);
  let line2 = Line::new((WIDTH as i32 -1, 0), (0, HEIGHT as i32 -1), FOREGROUND_COLOR);
  
  line1.draw(&mut canvas);
  line2.draw(&mut canvas);
  
  outline_circle(&mut canvas, 200, 200, 100, FOREGROUND_COLOR.to_u32());
  
  let res = export::save_as_ppm(&canvas, "tests/line.ppm");
  
  assert!(res.is_ok());
}

#[test]
fn bandeira_japao() {
  const SIZE: usize = 1000;
  const WIDTH: usize = 3 * SIZE;
  const HEIGHT: usize = 2 * SIZE;
  let background = RGBAColor::new(255, 255, 255, 255);
  // let red = RGBAColor::new("a8323a");
  // let red = RGBAColor::new(168, 50, 58, 255);
  let red = RGBAColor::new(176, 0, 15, 255);
  
  let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
  fill(&mut canvas, background.to_u32());
  
  fill_circle(&mut canvas, WIDTH as isize/2, HEIGHT as isize/2, HEIGHT * 3 / 10, red.to_u32());
  
  let res = export::save_as_ppm(&canvas, "tests/japan.ppm");
  
  assert!(res.is_ok());
}

#[test]
fn xml_tokenize() {
  use std::io::{self, Read};
  use std::fs::File;
  
  use olivers::xml_parser::xml_tokenize;
  
  let mut file_path = String::new();
  let stdin = io::stdin();
  let _ = stdin.read_line(&mut file_path);
  file_path.pop();
  println!("{file_path}");
  
  let mut file = File::open(file_path).unwrap();
  
  let mut contents = String::new();
  let _ = file.read_to_string(&mut contents);
  
  let tokens = xml_tokenize(<String as AsRef<str>>::as_ref(&contents));
  
  for t in tokens {
    println!("-> {} <-", t);
  }
}
