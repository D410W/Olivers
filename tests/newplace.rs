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
