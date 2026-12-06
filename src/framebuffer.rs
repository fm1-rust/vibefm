/// Width of the VIBE FM display in pixels.
pub const WIDTH: usize = 480;
/// Height of the VIBE FM display in pixels.
pub const HEIGHT: usize = 320;
/// Number of row-major RGB565 pixels in a display frame.
pub const PIXELS: usize = WIDTH * HEIGHT;

/// Exclusive access to the framebuffer for one draw callback.
#[derive(Debug)]
pub struct Framebuffer<'a>(&'a mut [u16; PIXELS]);

impl<'a> Framebuffer<'a> {
    /// Borrow a complete RGB565 framebuffer for drawing.
    pub fn new(pixels: &'a mut [u16; PIXELS]) -> Self {
        Self(pixels)
    }

    /// Access the display's native pixels in row-major order.
    pub fn pixels_mut(&mut self) -> &mut [u16; PIXELS] {
        self.0
    }
}

#[cfg(feature = "embedded-graphics")]
mod graphics {
    use super::*;
    use core::convert::Infallible;
    use embedded_graphics_core::{
        Pixel,
        draw_target::DrawTarget,
        geometry::{OriginDimensions, Point, Size},
        pixelcolor::{IntoStorage, Rgb565},
        primitives::Rectangle,
    };

    impl OriginDimensions for Framebuffer<'_> {
        fn size(&self) -> Size {
            Size::new(WIDTH as u32, HEIGHT as u32)
        }
    }

    impl DrawTarget for Framebuffer<'_> {
        type Color = Rgb565;
        type Error = Infallible;

        fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
        where
            I: IntoIterator<Item = Pixel<Rgb565>>,
        {
            let (rows, _) = self.0.as_chunks_mut::<WIDTH>();
            for Pixel(Point { x, y }, color) in pixels {
                if let Some(pixel) = rows
                    .get_mut(y as usize)
                    .and_then(|row| row.get_mut(x as usize))
                {
                    *pixel = color.into_storage();
                }
            }
            Ok(())
        }

        fn fill_solid(&mut self, area: &Rectangle, color: Rgb565) -> Result<(), Self::Error> {
            let clipped = area.intersection(&Rectangle::new(Point::zero(), self.size()));
            if clipped.is_zero_sized() {
                return Ok(());
            }
            let columns = clipped.columns();
            let (rows, _) = self.0.as_chunks_mut::<WIDTH>();
            for y in clipped.rows() {
                rows[y as usize][columns.start as usize..columns.end as usize]
                    .fill(color.into_storage());
            }
            Ok(())
        }
    }

    #[cfg(test)]
    #[test]
    fn clips_pixels_and_rectangles_at_the_frame_edges() {
        let mut pixels = [0u16; PIXELS];
        let mut frame = Framebuffer::new(&mut pixels);
        let color = Rgb565::new(31, 63, 31);
        let area = Rectangle::new(Point::new(-1, HEIGHT as i32 - 1), Size::new(3, 2));
        frame.fill_solid(&area, color).unwrap();
        frame
            .draw_iter([
                Pixel(Point::new(WIDTH as i32, 0), color),
                Pixel(Point::new(-1, -1), color),
            ])
            .unwrap();
        assert_eq!(&pixels[PIXELS - WIDTH..][..3], &[0xffff, 0xffff, 0]);
        assert_eq!(pixels.iter().filter(|p| **p != 0).count(), 2);
    }
}
