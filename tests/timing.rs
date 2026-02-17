use std::time::Instant;

// use rasterizer_pencil::shapes::fill_rect;

#[test]
fn timing() {
  const WIDTH: usize = 300;
  const HEIGHT: usize = 300;
  const TESTS: usize = 10000;

  let mut _pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();

  let mut now = Instant::now();
  for _ in 0..TESTS {
    // fill_rect_1(&mut pixels, WIDTH, HEIGHT, 0, 0, WIDTH, HEIGHT, 0x2020FFFF);
  }
  let mut elapsed = now.elapsed();
  
  println!("function 1: {}", elapsed.as_secs_f32());
  
  now = Instant::now();
  for _ in 0..TESTS {
    // fill_rect_2(&mut pixels, WIDTH, HEIGHT, 0, 0, WIDTH, HEIGHT, 0x2020FFFF);
  }
  elapsed = now.elapsed();
  
  println!("function 2: {}", elapsed.as_secs_f32());
}
