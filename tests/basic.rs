use olivers::{canvas, shapes, export};

#[test]
fn rect() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
  const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
  let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
    
  shapes::fill(&mut canvas, BACKGROUND_COLOR);
  assert_eq!(canvas.get(0), BACKGROUND_COLOR);
  
  shapes::fill_rect(&mut canvas, 20, 20, 80, 80, FOREGROUND_COLOR);
  shapes::outline_rect(&mut canvas, 20, 20, 80, 80, 0x000000FF);
  
  // olivers::shapes::draw_line(&mut canvas, 100, 20, 100, 100, 0xFF0000FF);
  
  let res = export::save_as_ppm(&canvas, "tests/rect.ppm");
  assert!(res.is_ok());
}

#[test]
fn circle() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
  const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
  let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
  shapes::fill(&mut canvas, BACKGROUND_COLOR);
  assert_eq!(canvas.get(0), BACKGROUND_COLOR);
  
  shapes::fill_circle(&mut canvas, 80, 80, 20, FOREGROUND_COLOR);
  
  shapes::outline_circle(&mut canvas, 80, 80, 20, 0x000000FF);
  
  let res = export::save_as_ppm(&canvas, "tests/circle.ppm");
  assert!(res.is_ok());
}

#[test]
fn canvas() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
  const FOREGROUND_COLOR: u32 = 0x4040D0FF;

  let pixels = &mut vec![0u32; WIDTH*HEIGHT].into_boxed_slice();

  {
    let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
    
    shapes::fill(&mut canvas, BACKGROUND_COLOR);
    
    let mut canvases = canvas.split_rows(2);
    
    shapes::fill(&mut canvases[2], FOREGROUND_COLOR);
  }
  
  let canvas = canvas::Canvas::from_slice(pixels, WIDTH, HEIGHT).unwrap();
  
  let res = export::save_as_ppm(&canvas, "tests/canvas.ppm");
  assert!(res.is_ok());
}
