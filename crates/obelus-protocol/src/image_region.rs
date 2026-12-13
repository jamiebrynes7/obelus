use std::num::NonZeroU32;

use crate::attachment::AttachmentDetails;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRegion {
    x: u32,
    y: u32,
    width: NonZeroU32,
    height: NonZeroU32,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid region [{x}, {y}, {width}, {height}]: width and height are at least 1")]
pub struct InvalidPixelRegion {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl TryFrom<[u32; 4]> for PixelRegion {
    type Error = InvalidPixelRegion;

    fn try_from([x, y, width, height]: [u32; 4]) -> Result<Self, Self::Error> {
        let (Some(region_width), Some(region_height)) =
            (NonZeroU32::new(width), NonZeroU32::new(height))
        else {
            return Err(InvalidPixelRegion {
                x,
                y,
                width,
                height,
            });
        };
        Ok(Self::new(x, y, region_width, region_height))
    }
}

impl From<PixelRegion> for [u32; 4] {
    fn from(region: PixelRegion) -> Self {
        [region.x, region.y, region.width.get(), region.height.get()]
    }
}

impl PixelRegion {
    pub fn new(x: u32, y: u32, width: NonZeroU32, height: NonZeroU32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn fits_within(&self, details: AttachmentDetails) -> bool {
        let AttachmentDetails::Image { width, height } = details;
        let reaches = |start: u32, extent: NonZeroU32| u64::from(start) + u64::from(extent.get());
        reaches(self.x, self.width) <= u64::from(width.get())
            && reaches(self.y, self.height) <= u64::from(height.get())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRegion {
    pub image: String,
    pub region: PixelRegion,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::image_details;

    #[test]
    fn a_region_has_area() {
        assert!(PixelRegion::try_from([0, 0, 1, 1]).is_ok());
        assert!(PixelRegion::try_from([4, 4, 0, 3]).is_err());
        assert!(PixelRegion::try_from([4, 4, 3, 0]).is_err());
    }

    #[test]
    fn a_region_fits_an_image_only_when_it_stays_within_both_dimensions() {
        let image = image_details(640, 480);
        let fits = |region: [u32; 4]| PixelRegion::try_from(region).unwrap().fits_within(image);

        assert!(fits([0, 0, 640, 480]));
        assert!(fits([600, 400, 40, 80]));
        assert!(!fits([601, 0, 40, 1]));
        assert!(!fits([0, 400, 1, 81]));
        assert!(!fits([u32::MAX, 0, u32::MAX, 1]));
    }
}
