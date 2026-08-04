// use olivers::{canvas, shapes, export};

// #[test]
// fn rect() {
//   const WIDTH: usize = 1280;
//   const HEIGHT: usize = 720;
//   const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
//   const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
    
//   shapes::fill(&mut canvas, BACKGROUND_COLOR);
//   assert_eq!(canvas.get(0), BACKGROUND_COLOR);
  
//   shapes::fill_rect(&mut canvas, 20, 20, 80, 80, FOREGROUND_COLOR);
//   shapes::outline_rect(&mut canvas, 20, 20, 80, 80, 0x000000FF);

//   shapes::fill_rect(&mut canvas, 1240, 680, 80, 80, FOREGROUND_COLOR);
//   shapes::fill_rect(&mut canvas, -40, -40, 80, 80, FOREGROUND_COLOR);
  
//   let res = export::save_as_ppm(&canvas, "tests/rect.ppm");
//   assert!(res.is_ok());
// }

// #[test]
// fn circle() {
//   const WIDTH: usize = 1280;
//   const HEIGHT: usize = 720;
//   const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
//   const FOREGROUND_COLOR: u32 = 0x4040D0FF;
  
//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
//   shapes::fill(&mut canvas, BACKGROUND_COLOR);
//   assert_eq!(canvas.get(0), BACKGROUND_COLOR);
  
//   shapes::fill_circle(&mut canvas, 80, 80, 20, FOREGROUND_COLOR);  
//   shapes::outline_circle(&mut canvas, 80, 80, 20, 0x000000FF);
  
//   shapes::fill_circle(&mut canvas, -10, -10, 40, FOREGROUND_COLOR);
//   shapes::fill_circle(&mut canvas, 1281, 721, 40, FOREGROUND_COLOR);
  
//   let res = export::save_as_ppm(&canvas, "tests/circle.ppm");
//   assert!(res.is_ok());
// }

// #[test]
// fn canvas() {
//   const WIDTH: usize = 1280;
//   const HEIGHT: usize = 720;
//   const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
//   const FOREGROUND_COLOR: u32 = 0x4040D0FF;

//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
//   shapes::fill(&mut canvas, BACKGROUND_COLOR);

//   {
//     let mut canvases = canvas.split_rows(2);
    
//     shapes::fill(&mut canvases[2], FOREGROUND_COLOR);
//   }
  
//   let res = export::save_as_ppm(&canvas, "tests/canvas.ppm");
//   assert!(res.is_ok());
// }

// #[test]
// fn export_video() {
//   const WIDTH: usize = 1280;
//   const HEIGHT: usize = 720;
//   const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
//   const FOREGROUND_COLOR: u32 = 0x4040D0FF;

//   const FPS: usize = 60;
//   const FRAMES: usize = 200;

//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
    
//   let mut video_writer = match export::save_as_y4m(&canvas, FPS, "tests/export_video.y4m", export::ComprTypeY4M::C420) {
//     Ok(vw) => vw,
//     Err(e) => panic!("{:?}", e),
//   };

//   for i in 0..FRAMES {
//     shapes::fill(&mut canvas, BACKGROUND_COLOR);
    
//     let circle_pos = (i * WIDTH) as isize / 200;
    
//     shapes::fill_circle(&mut canvas, circle_pos, HEIGHT as isize / 2, 60, FOREGROUND_COLOR);
        
//     let res = video_writer.write_frame(&canvas);
//     assert!(res.is_ok());
//   }
// }

// #[test]
// fn triangle() {
//   const WIDTH: usize = 1280;
//   const HEIGHT: usize = 720;
//   const BACKGROUND_COLOR: u32 = 0xFFFFFFFF;
//   const FOREGROUND_COLOR: u32 = 0x4040D0FF;

//   let mut pixels = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
//   let mut canvas = canvas::Canvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
//   shapes::fill(&mut canvas, BACKGROUND_COLOR);
//   shapes::fill_triangle(&mut canvas,
//                         10, 10,
//                         WIDTH as isize /2, HEIGHT as isize /4,
//                         WIDTH as isize /2, HEIGHT as isize /2,
//                         0xFF0000FF);
//   shapes::fill_triangle(&mut canvas,
//                         10, 10,
//                         WIDTH as isize /2, HEIGHT as isize /4,
//                         WIDTH as isize /2, 10,
//                         0x0000FFFF);
//   shapes::fill_triangle(&mut canvas,
//                         10, 10,
//                         WIDTH as isize /2, HEIGHT as isize /2,
//                         10, HEIGHT as isize /2,
//                         0x00FF00FF);
//   shapes::fill_triangle(&mut canvas,
//                         10, 10,
//                         WIDTH as isize /4, 10,
//                         -(WIDTH as isize) /2, HEIGHT as isize /2,
//                         0xFF00FFFF);
  
//   let res = export::save_as_ppm(&canvas, "tests/triangle.ppm");
//   assert!(res.is_ok());
// }
