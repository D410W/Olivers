use crate::canvas::Canvas;

pub fn fill(canvas: &mut Canvas, color: u32) {
  canvas.pixels.fill(color);
}

#[inline(always)]
pub fn safe_set_pixel(canvas: &mut Canvas, x: isize, y: isize, color: u32) -> bool {
  
  if x >= 0 && y >= 0 {
    let x = x as usize;
    let y = y as usize;
    
    if x < canvas.width && y < canvas.height {
      canvas.pixels[y * canvas.width + x] = color;
      return true;
    }
  }
  
  return false;
}

pub fn draw_line(canvas: &mut Canvas,
                 x0: isize, y0: isize, x1: isize, y1: isize,
                 color: u32) {
  let dx = (x1 - x0).abs();
  let dy = (y1 - y0).abs();
  let sx: isize = if x0 > x1 { -1 } else { 1 };
  let sy: isize = if y0 > y1 { -1 } else { 1 };
  
  let vertical = dy > dx;
  
  let mut x = x0;
  let mut y = y0;
  
  if vertical {
    let mut d = (2*dx - dy) as isize;
    
    for _ in 0..=dy {
      safe_set_pixel(canvas, x, y, color);
      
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
      safe_set_pixel(canvas, x, y, color);
      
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

pub fn fill_rect(canvas: &mut Canvas,
                 rect_x: isize, rect_y: isize, rect_width: usize, rect_height: usize,
                 color: u32) {
  if rect_x >= canvas.width as isize || rect_y >= canvas.height as isize { return; }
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
  
  let safe_rect_height = (rect_y + rect_height).min(canvas.height) - rect_y;
  let safe_rect_width = (rect_x + rect_width).min(canvas.width) - rect_x;
  
  canvas.pixels.chunks_exact_mut(canvas.width)
    .skip(rect_y)
    .take(safe_rect_height)
    .for_each(|row| {
      row[rect_x..rect_x + safe_rect_width].fill(color);
    });
}

pub fn outline_rect(canvas: &mut Canvas,
                    rect_x: isize, rect_y: isize, rect_width: isize, rect_height: isize, // line_width: usize
                    color: u32) {
  if rect_x >= canvas.width as isize || rect_y >= canvas.height as isize { return; }
  
  draw_line(canvas, rect_x, rect_y,
            rect_x + rect_width, rect_y,
            color);
  draw_line(canvas, rect_x, rect_y + rect_height,
            rect_x + rect_width, rect_y + rect_height,
            color);
  draw_line(canvas, rect_x, rect_y,
            rect_x, rect_y + rect_height,
            color);
  draw_line(canvas, rect_x + rect_width, rect_y,
            rect_x + rect_width, rect_y + rect_height,
            color);
}

pub fn fill_circle(canvas: &mut Canvas,
                   center_x: isize, center_y: isize, radius: usize,
                   color: u32) {
  let center_x = center_x as isize;
  let center_y = center_y as isize;
  let radius = radius as isize;
  
  for y in (0)..=(radius) {    
    for x in (0)..=(radius) {      
      if y*y + x*x <= radius*radius {
        safe_set_pixel(canvas, center_x + x, center_y + y, color);
        safe_set_pixel(canvas, center_x - x, center_y + y, color);
        safe_set_pixel(canvas, center_x + x, center_y - y, color);
        safe_set_pixel(canvas, center_x - x, center_y - y, color);
      } else {
        break;
      }
    }
  }
}

pub fn outline_circle(canvas: &mut Canvas,
                      center_x: isize, center_y: isize, radius: usize,
                      color: u32) {
  // only need to do 1/8th of circumference
  let radius = radius as isize;
  
  let mut y = radius;
  for x in 0..radius {
    while x*x + y*y > radius*radius {
      y -= 1;
    }
    safe_set_pixel(canvas, center_x + x, center_y + y, color);
    safe_set_pixel(canvas, center_x - x, center_y + y, color);
    safe_set_pixel(canvas, center_x + x, center_y - y, color);
    safe_set_pixel(canvas, center_x - x, center_y - y, color);

    safe_set_pixel(canvas, center_x + y, center_y + x, color);
    safe_set_pixel(canvas, center_x - y, center_y + x, color);
    safe_set_pixel(canvas, center_x + y, center_y - x, color);
    safe_set_pixel(canvas, center_x - y, center_y - x, color);
  }
}

pub fn fill_triangle(canvas: &mut Canvas,
                     x1: isize, y1: isize, x2: isize, y2: isize, x3: isize, y3: isize,
                     color: u32) {
  let mut top = (x1, y1);
  let mut mid = (x2, y2);
  let mut bot = (x3, y3);
  
  if top.1 > mid.1 { std::mem::swap(&mut top, &mut mid); }
  if mid.1 > bot.1 { std::mem::swap(&mut mid, &mut bot); }
  if top.1 > mid.1 { std::mem::swap(&mut top, &mut mid); }
  
  let mut transition_drawn = false;
  
  { // upper part
    let sdx = mid.0 - top.0; // shorter line's dx
    let sdy = mid.1 - top.1; // shorter line's dy
    let ldx = bot.0 - top.0; // longer line's dy
    let ldy = bot.1 - top.1; // longer line's dx
    
    for y in top.1 ..= mid.1 {
      if y < 0 || y >= canvas.height as isize { continue; }
      
      if y == mid.1 { transition_drawn = true; }

      if sdy != 0 && ldy != 0 {
        let sx = (y - top.1) * sdx / sdy + top.0;
        let lx = (y - top.1) * ldx / ldy + top.0;
        
        let (left_x, right_x) = match sx < lx {
          true => (sx, lx),
          false => (lx, sx),
        };
        
        if right_x < 0 || left_x >= canvas.width as isize { continue; }
        
        let right_x = right_x.min(canvas.width as isize -1).max(0);
        let left_x = left_x.min(canvas.width as isize -1).max(0);
        
        canvas.pixels
          [y as usize * canvas.width..(y as usize + 1)*canvas.width]
          [left_x as usize..=right_x as usize].fill(color);
      }
    }
  }
  
  { // lower part
    let sdx = bot.0 - mid.0; // shorter line's dx
    let sdy = bot.1 - mid.1; // shorter line's dy
    let ldx = bot.0 - top.0; // longer line's dy
    let ldy = bot.1 - top.1; // longer line's dx
    
    let iter = match transition_drawn {
      true => mid.1 + 1.. bot.1,
      false => mid.1 .. bot.1,
    };
    
    for y in iter {
      if y < 0 || y >= canvas.height as isize { continue; }
      
      if sdy != 0 && ldy != 0 {
        let sx = (y - mid.1) * sdx / sdy + mid.0;
        let lx = (y - top.1) * ldx / ldy + top.0;
        
        let (left_x, right_x) = match sx < lx {
          true => (sx, lx),
          false => (lx, sx),
        };
        
        if right_x < 0 || left_x >= canvas.width as isize { continue; }
        
        let right_x = right_x.min(canvas.width as isize -1).max(0);
        let left_x = left_x.min(canvas.width as isize -1).max(0);
        
        canvas.pixels
          [y as usize * canvas.width..(y as usize + 1)*canvas.width]
          [left_x as usize..=right_x as usize].fill(color);
      }
    }
  }
}
