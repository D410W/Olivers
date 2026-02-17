use rasterizer_pencil;

#[test]
fn rect() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
  const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
  let mut canvas = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  
  rasterizer_pencil::shapes::fill(&mut canvas, WIDTH, HEIGHT, BACKGROUND_COLOR);
  assert_eq!(canvas[0], BACKGROUND_COLOR);
  
  rasterizer_pencil::shapes::fill_rect(&mut canvas, WIDTH, HEIGHT, 20, 20, 80, 80, FOREGROUND_COLOR);
  rasterizer_pencil::shapes::outline_rect(&mut canvas, WIDTH, HEIGHT, 20, 20, 80, 80, 0x000000FF);
  
  // rasterizer_pencil::shapes::draw_line(&mut canvas, WIDTH, HEIGHT, 100, 20, 100, 100, 0xFF0000FF);
  
  let res = rasterizer_pencil::export::save_as_ppm(&canvas, WIDTH, HEIGHT, "tests/rect.ppm");
  assert!(res.is_ok());
}
