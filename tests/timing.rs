// use std::time::Instant;

// use olivers::{shapes, canvas};

// #[test]
// fn timing() {
//   const WIDTH: usize = 300;
//   const HEIGHT: usize = 300;
//   const TESTS: usize = 10000;

//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut pixels, WIDTH, HEIGHT).unwrap();

//   let mut now = Instant::now();
//   for _ in 0..TESTS {
//     shapes::fill_rect(&mut canvas, 0, 0, WIDTH, HEIGHT, 0x2020FFFF);
//   }
//   let mut elapsed = now.elapsed();
  
//   println!("function 1: {}", elapsed.as_secs_f32());
  
//   now = Instant::now();
//   for _ in 0..TESTS {
//     // fill_rect_2(&mut pixels, WIDTH, HEIGHT, 0, 0, WIDTH, HEIGHT, 0x2020FFFF);
//   }
//   elapsed = now.elapsed();
  
//   println!("function 2: {}", elapsed.as_secs_f32());
// }
