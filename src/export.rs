use std::fs::File;
use std::path::{Path, PathBuf};
use std::io::{Write, BufWriter};

use crate::canvas::{Canvas, CanvasError};

pub fn save_as_ppm(canvas: &Canvas, save_path: impl AsRef<Path>) -> std::io::Result<()> {
  let header = format!("P6\n{} {}\n255\n", canvas.width, canvas.height);
  
  let f = File::create(save_path.as_ref())?;
  let mut writer = BufWriter::new(f);
  writer.write_all(header.as_ref())?;
  
  let (mut r, mut b, mut g);
  for color in canvas.pixels.iter() {
    r = (color >> 8) as u8;
    g = (color >> 16) as u8;
    b = (color >> 24) as u8;
        
    writer.write_all(&[r, g, b])?;
  }

  Ok(())
}

pub fn save_as_bmp() {}

pub fn save_as_dds() {}

pub fn save_as_y4m(canvas: &Canvas, fps: usize, save_path: impl AsRef<Path>, compr_type: ComprTypeY4M) -> Result<VideoExportHandle, CanvasError> {
  let f = match File::create(save_path.as_ref()) {
    Err(e) => return Err(CanvasError::ExportFailure{ path: save_path.as_ref().to_path_buf(), io_error: e }),
    Ok(file) => file,
  };
  
  let mut vhandle = VideoExportHandle{
    writer: BufWriter::new(f),
    file_path: save_path.as_ref().to_path_buf(),
    compression: compr_type,
    fps,
    width: canvas.width,
    height: canvas.height,    
  };
  
  let _ = vhandle.write_header()?;
  
  return Ok(vhandle);
}

pub enum ComprTypeY4M {
  C444,
  C422,
  C420,
}

pub struct VideoExportHandle {
  writer: BufWriter<File>,
  file_path: PathBuf,
  
  compression: ComprTypeY4M,
  fps: usize,
  width: usize,
  height: usize,
}

impl VideoExportHandle {
  pub fn close(self) { }
  
  fn write_header(&mut self) -> Result<(), CanvasError> {
    let compression = match self.compression {
      ComprTypeY4M::C444 => "C444",
      ComprTypeY4M::C422 => "C422",
      ComprTypeY4M::C420 => "C420",
    };
    let header = format!("YUV4MPEG2 W{} H{} F{}:1 Ip A1:1 {}\n",
                         self.width, self.height, self.fps, compression);
    
    if let Err(e) = self.writer.write_all(header.as_ref()) {
      return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
    }
    
    Ok(())
  }
  
  #[inline(always)]
  fn u32_to_y(col: u32) -> u8 {
    let [_a, r, g, b]: [u8; 4] = col.to_le_bytes();
    return ( 16.0 + (65.738 * r as f32 + 129.057 * g as f32 + 25.064 * b as f32) / 256.0 ) as u8;
  }
  #[inline(always)]
  fn u32_to_cb(col: u32) -> u8 {
    let [_a, r, g, b]: [u8; 4] = col.to_le_bytes();
    return ( 128.0 + (-37.945 * r as f32 - 74.494 * g as f32 + 112.439 * b as f32) / 256.0 ) as u8;
  }
  #[inline(always)]
  fn u32_to_cr(col: u32) -> u8 {
    let [_a, r, g, b]: [u8; 4] = col.to_le_bytes();
    return ( 128.0 + (112.439 * r as f32 - 94.154 * g as f32 - 18.285 * b as f32) / 256.0 ) as u8;
  }
  
  pub fn write_frame(&mut self, canvas: &Canvas) -> Result<(), CanvasError> {
    if let Err(e) = self.writer.write_all(b"FRAME\n") {
      return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
    }
    
    // writing y
    for p in canvas.pixels.iter() {
      if let Err(e) = self.writer.write_all(&[Self::u32_to_y(*p)]) {
        return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
      }
    }
    
    let c444_iter = canvas.pixels.iter();
    
    let c422_iter = canvas.pixels.chunks_exact(2);
    
    let iter_rows1 = canvas.pixels.chunks_exact(self.width).enumerate().filter(|(i, _)| i % 2 == 0).map(|x| x.1.chunks_exact(2)).flatten();
    let iter_rows2 = canvas.pixels.chunks_exact(self.width).enumerate().filter(|(i, _)| i % 2 == 1).map(|x| x.1.chunks_exact(2)).flatten();
    let c420_iter = iter_rows1.zip(iter_rows2).map( |x| (x.0[0], x.0[1], x.1[0], x.1[1]) );
    
    match self.compression {
    ComprTypeY4M::C444 => {
      // writing cb
      for p in c444_iter.clone() {
        if let Err(e) = self.writer.write_all(&[Self::u32_to_cb(*p)]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
      // writing cr
      for p in c444_iter {
        if let Err(e) = self.writer.write_all(&[Self::u32_to_cr(*p)]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
    },
    ComprTypeY4M::C422 => {
      // writing cb
      for p in c422_iter.clone() {
        let average = ((Self::u32_to_cb(p[0]) as u32 +
                         Self::u32_to_cb(p[1]) as u32) >> 1) as u8;
        if let Err(e) = self.writer.write_all(&[average]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
      // writing cr
      for p in c422_iter {
        let average = ((Self::u32_to_cr(p[0]) as u32 +
                        Self::u32_to_cr(p[1]) as u32) >> 1) as u8;
        if let Err(e) = self.writer.write_all(&[average]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
    },
    ComprTypeY4M::C420 => {
      // writing cb
      for p in c420_iter.clone() {
        let average = ((Self::u32_to_cb(p.0) as u32 +
                        Self::u32_to_cb(p.1) as u32 + 
                        Self::u32_to_cb(p.2) as u32 + 
                        Self::u32_to_cb(p.3) as u32) >> 2) as u8;
        if let Err(e) = self.writer.write_all(&[average]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
      // writing cr
      for p in c420_iter {
        let average = ((Self::u32_to_cr(p.0) as u32 +
                        Self::u32_to_cr(p.1) as u32 + 
                        Self::u32_to_cr(p.2) as u32 + 
                        Self::u32_to_cr(p.3) as u32) >> 2) as u8;
        if let Err(e) = self.writer.write_all(&[average]) {
          return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
        }
      }
    },
    }
    
    // let colors_iter = canvas.pixels.iter().enumerate().filter(
    //   |(idx, _)| match self.compression {
    //     ComprTypeY4M::C444 => true,
    //     ComprTypeY4M::C422 => idx % 2 == 0,
    //     ComprTypeY4M::C420 => ((idx / self.width) % 2 == 0) && (idx % 2 == 0),
    //   } 
    // );
    
    // // writing cb
    // for p in colors_iter.clone() {
    //   let [_a, r, g, b]: [u8; 4] = p.1.to_le_bytes();
    //   let cb = ( 128.0 + (-37.945 * r as f32 - 74.494 * g as f32 + 112.439 * b as f32) / 256.0 ) as u8;
      
    //   if let Err(e) = self.writer.write_all(&[cb]) {
    //     return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
    //   }
    // }
    
    // // writing cr
    // for p in colors_iter {
    //   let [_a, r, g, b]: [u8; 4] = p.1.to_le_bytes();
    //   let cr = ( 128.0 + (112.439 * r as f32 - 94.154 * g as f32 - 18.285 * b as f32) / 256.0 ) as u8;
      
    //   if let Err(e) = self.writer.write_all(&[cr]) {
    //     return Err(CanvasError::ExportFailure{ path: self.file_path.clone(), io_error: e });
    //   }
    // }
    
    Ok(())
  }
}
