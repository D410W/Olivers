use crate::canvas::Canvas;

pub fn fill(canvas: Canvas, color: u32) {
  if let Some(pixels) = canvas.pixels {
    pixels[0..(canvas.width * canvas.height)].fill(color);
  }
}

#[inline(always)]
pub fn safe_set_pixel(pixels: &mut [u32], p_width: usize, p_height: usize,
                      x: isize, y: isize,
                      color: u32) -> bool {
  if x >= 0 && y >= 0 {
    let x = x as usize;
    let y = y as usize;
    
    if x < p_width && y < p_height {
      pixels[y * p_width + x] = color;
      return true;
    }
  }
  
  return false;
}

pub fn draw_line(pixels: &mut [u32], p_width: usize, p_height: usize,
                 x0: usize, y0: usize, x1: usize, y1: usize,
                 color: u32) {
  let dx = (x1 as isize - x0 as isize).abs();
  let dy = (y1 as isize - y0 as isize).abs();
  let sx: isize = if x0 > x1 { -1 } else { 1 };
  let sy: isize = if y0 > y1 { -1 } else { 1 };
  
  let vertical = dy > dx;
  
  let mut x = x0 as isize;
  let mut y = y0 as isize;
  
  if vertical {
    let mut d = (2*dx - dy) as isize;
    
    for _ in 0..=dy {
      if y < 0 || x < 0 || y >= p_height as isize || x >= p_width as isize { continue; }
      pixels[y as usize * p_width + x as usize] = color;
      
      if d > 0 {
        x += sx;
        d += 2 * (dx - dy);
      } else {
        d += 2 * dx;
      }
      
      y += sy;
    }
  } else {
    let mut d = (2*dy - dx) as isize;
    
    for _ in 0..=dx {
      if y < 0 || x < 0 || y >= p_height as isize || x >= p_width as isize { continue; }
      pixels[y as usize * p_width + x as usize] = color;
      
      if d > 0 {
        y += sy;
        d += 2 * (dy - dx);
      } else {
        d += 2 * dy;
      }
      
      x += sx;
    }
  }
}

pub fn fill_rect(pixels: &mut [u32], p_width: usize, p_height: usize,
                 rect_x: isize, rect_y: isize, rect_width: usize, rect_height: usize,
                 color: u32) {
  if rect_x >= p_width as isize || rect_y >= p_height as isize { return; }
  let mut rect_width = rect_width as isize;
  let mut rect_height = rect_height as isize;
  
  if rect_x < 0 {
    rect_width = (rect_width + rect_x).max(0)
  }
  if rect_y < 0 {
    rect_height = (rect_height + rect_y).max(0)
  }
  
  let rect_width = rect_width as usize;
  let rect_height = rect_height as usize;
  let rect_x = rect_x.max(0) as usize;
  let rect_y = rect_y.max(0) as usize;
  
  let safe_rect_height = (rect_y + rect_height).min(p_height) - rect_y;
  let safe_rect_width = (rect_x + rect_width).min(p_width) - rect_x;
  
  pixels.chunks_exact_mut(p_width)
    .skip(rect_y)
    .take(safe_rect_height)
    .for_each(|row| {
      row[rect_x..rect_x + safe_rect_width].fill(color);
    });
}

pub fn outline_rect(pixels: &mut [u32], p_width: usize, p_height: usize,
                    rect_x: isize, rect_y: isize, rect_width: usize, rect_height: usize, //line_width: usize
                    color: u32) {
  if rect_x >= p_width as isize || rect_y >= p_height as isize { return; }
    
  draw_line(pixels, p_width, p_height,
           (rect_x                      ) as usize, (rect_y                       ) as usize,
           (rect_x + rect_width as isize) as usize, (rect_y                       ) as usize,
            color);
  draw_line(pixels, p_width, p_height,
           (rect_x                      ) as usize, (rect_y + rect_height as isize) as usize,
           (rect_x + rect_width as isize) as usize, (rect_y + rect_height as isize) as usize,
            color);
  draw_line(pixels, p_width, p_height,
           (rect_x                      ) as usize, (rect_y                       ) as usize,
           (rect_x                      ) as usize, (rect_y + rect_height as isize) as usize,
            color);
  draw_line(pixels, p_width, p_height,
           (rect_x + rect_width as isize) as usize, (rect_y                       ) as usize,
           (rect_x + rect_width as isize) as usize, (rect_y + rect_height as isize) as usize,
            color);
}

pub fn fill_circle(pixels: &mut [u32], p_width: usize, p_height: usize,
                   center_x: isize, center_y: isize, radius: usize,
                   color: u32) {
  let center_x = center_x as isize;
  let center_y = center_y as isize;
  let radius = radius as isize;
  
  for y in (0)..=(radius) {    
    for x in (0)..=(radius) {      
      if y*y + x*x <= radius*radius {
        safe_set_pixel(pixels, p_width, p_height, center_x + x, center_y + y, color);
        safe_set_pixel(pixels, p_width, p_height, center_x - x, center_y + y, color);
        safe_set_pixel(pixels, p_width, p_height, center_x + x, center_y - y, color);
        safe_set_pixel(pixels, p_width, p_height, center_x - x, center_y - y, color);
      } else {
        break;
      }
    }
  }
}

pub fn outline_circle(pixels: &mut [u32], p_width: usize, p_height: usize,
                      center_x: isize, center_y: isize, radius: usize,
                      color: u32) {
  // only need to do 1/8th of circumference
  let radius = radius as isize;
  
  let mut y = radius;
  for x in 0..radius {
    while x*x + y*y > radius*radius {
      y -= 1;
    }
    safe_set_pixel(pixels, p_width, p_height, center_x + x, center_y + y, color);
    safe_set_pixel(pixels, p_width, p_height, center_x - x, center_y + y, color);
    safe_set_pixel(pixels, p_width, p_height, center_x + x, center_y - y, color);
    safe_set_pixel(pixels, p_width, p_height, center_x - x, center_y - y, color);

    safe_set_pixel(pixels, p_width, p_height, center_x + y, center_y + x, color);
    safe_set_pixel(pixels, p_width, p_height, center_x - y, center_y + x, color);
    safe_set_pixel(pixels, p_width, p_height, center_x + y, center_y - x, color);
    safe_set_pixel(pixels, p_width, p_height, center_x - y, center_y - x, color);
  }
}

pub fn fill_triangle(pixels: &mut [u32], p_width: usize, p_height: usize,
                      center_x: isize, center_y: isize, radius: usize,
                      color: u32) {
  
}
