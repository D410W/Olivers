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
  let mut canvas = canvas::BorrowedCanvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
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
  
  outline_circle(&mut canvas, 200, 200, 100, FOREGROUND_COLOR);
  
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
  let mut canvas = canvas::BorrowedCanvas::from_slice(&mut *pixels, WIDTH, HEIGHT).unwrap();
  
  canvas.fill(background);
  
  fill_circle(&mut canvas, WIDTH as isize/2, HEIGHT as isize/2, HEIGHT * 3 / 10, red);
  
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
  file_path.pop(); // removing '\n'
  
  let mut file = File::open(file_path).unwrap();
  
  let mut contents = String::new();
  let _ = file.read_to_string(&mut contents);
  
  let tokens = xml_tokenize(<String as AsRef<str>>::as_ref(&contents));
  
  for t in tokens {
    println!("-> {} <-", t);
  }
}

#[test]
fn median_filter() {
  use olivers::filter::{ Filter, AnyFilter };
  
  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  
  let col1 = RGBAColor::new(0,   0, 255, 255);
  let col2 = RGBAColor::new(0, 255, 255, 255);
  
  let mut pixels1 = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut pixels2 = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas1 = canvas::BorrowedCanvas::from_slice(&mut *pixels1, WIDTH, HEIGHT).unwrap();
  let mut canvas2 = canvas::BorrowedCanvas::from_slice(&mut *pixels2, WIDTH, HEIGHT).unwrap();
  
  for y in 0..HEIGHT {
    for x in 0..WIDTH {
      let interp = match x % 3 {
        0 => col1,
        1 => col1 * 0.5 + col2 * 0.5,
        _ => col2,
      };
      canvas1.set_xy(x, y, interp);
    }
  }
  
  fn f(pos: (usize, usize), canvas: &canvas::CanvasView) -> RGBAColor {
    let mut list: Vec<RGBAColor> = Vec::new();
    for j in -1..=1 {
      for i in -1..=1 {
        if let Some(c) = canvas.safe_get_xy(
          pos.0 as isize + i, pos.1 as isize + j
        ) {
          list.push(RGBAColor::from_u32(c));
        }
      }
    }
    
    list.sort_by(|c1, c2| {
      (
        c1.r + c1.g + c1.b
      ).total_cmp(
        &(c2.r + c2.g + c2.b)
      )
    });
    
    return list[list.len()/2];
  }
  
  let median_filter = AnyFilter::new(f);
  median_filter.apply_filter(&canvas1, &mut canvas2);
  
  let res = export::save_as_ppm(&canvas1, "tests/before_filter2.ppm");
  assert!(res.is_ok());

  let res = export::save_as_ppm(&canvas2, "tests/after_filter2.ppm");
  assert!(res.is_ok());
}

#[test]
fn petcc_animation() {
  use olivers::filter::{ Filter, AnyFilter };

  const WIDTH: usize = 1280;
  const HEIGHT: usize = 720;
  
  let background_color = RGBAColor::new(255, 255, 255, 255);
  let black =            RGBAColor::new(  0,   0,   0,   0);
  let ball_color =       RGBAColor::new(255,   0,   0, 255);
  let triangle_color =   RGBAColor::new(  0, 255, 255, 255);
  
  let mut pixels1 = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut pixels2 = vec![0u32; WIDTH*HEIGHT].into_boxed_slice();
  let mut canvas1 = canvas::BorrowedCanvas::from_slice(&mut *pixels1, WIDTH, HEIGHT).unwrap();
  let mut canvas2 = canvas::BorrowedCanvas::from_slice(&mut *pixels2, WIDTH, HEIGHT).unwrap();
  
  fn f(pos: (usize, usize), canvas: &canvas::CanvasView) -> RGBAColor {
    let mut counter = 0.;
    let mut avrg = RGBAColor::new(0, 0, 0, 0);
    
    for j in -1..=1 {
      for i in -1..=1 {
        if let Some(c) = canvas.safe_get_xy(
          pos.0 as isize + i, pos.1 as isize + j
        ) {
          avrg = avrg.unsafe_add(&RGBAColor::from_u32(c));
          counter += 1.;
        }
      }
    }
    
    return avrg * (1.0 / counter);
  }
  
  let blur = AnyFilter::new(f);
  
  let ball_radius = 50;
  let mut ball_x = 100.0;
  let mut ball_y = 100.0;
  let mut ball_vx = 100.0;
  let mut ball_vy = 0.0;
  
  let floor_y = HEIGHT-100;
  let floor = Line::new((0, floor_y as i32), (WIDTH as i32, floor_y as i32), black);
  let gravity = 1000.0;
  
  let fps = 10;
  let frames = fps * 6;
  
  let mut video_writer = match export::save_as_y4m(&canvas1, fps, "tests/petcc_anim.y4m", export::ComprTypeY4M::C420) {
    Ok(vw) => vw,
    Err(e) => panic!("{:?}", e),
  };
  
  for f in 0..frames {
    // physics update
    let delta = 1.0 / fps as f32;
    ball_vy += gravity * delta;
    ball_x += ball_vx * delta;
    ball_y += ball_vy * delta;
    
    if ball_y + ball_radius as f32 >= floor_y as f32 {
      ball_y = (floor_y - ball_radius) as f32;
      ball_vy *= -0.80;
    }
    // drawing into canvas1
    canvas1.fill_rgba(background_color); // clear
    floor.draw(&mut canvas1);
    fill_circle(&mut canvas1, ball_x as isize, ball_y as isize, ball_radius, ball_color);
    outline_circle(&mut canvas1, ball_x as isize, ball_y as isize, ball_radius, black);
    
    // blur filter into canvas2
    blur.apply_filter(&canvas1, &mut canvas2);
    
    // insert frame
    let res = video_writer.write_frame(&canvas2);
    assert!(res.is_ok());
  }
}
