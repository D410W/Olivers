use rasterizer_pencil;

#[test]
fn circle() {
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
  const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
  let mut canvas = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  
  rasterizer_pencil::shapes::fill(&mut canvas, WIDTH, HEIGHT, BACKGROUND_COLOR);
  assert_eq!(canvas[0], BACKGROUND_COLOR);
  
  rasterizer_pencil::shapes::fill_circle(&mut canvas, WIDTH, HEIGHT, 80, 80, 20, FOREGROUND_COLOR);
  
  rasterizer_pencil::shapes::outline_circle(&mut canvas, WIDTH, HEIGHT, 80, 80, 20, 0x000000FF);
  
  let res = rasterizer_pencil::export::save_as_ppm(&canvas, WIDTH, HEIGHT, "tests/circle.ppm");
  assert!(res.is_ok());
}
