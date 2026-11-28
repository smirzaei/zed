use gpui::{Pixels, Size, px, size};

pub(super) struct StartupSize {
    preferred: Size<Pixels>,
    bounds: Option<Size<Pixels>>,
}

impl StartupSize {
    pub(super) fn new(preferred: Size<Pixels>) -> Self {
        Self {
            preferred,
            bounds: None,
        }
    }

    pub(super) fn set_bounds(&mut self, width: i32, height: i32) {
        self.bounds = (width > 0 && height > 0).then(|| size(px(width as f32), px(height as f32)));
    }

    pub(super) fn fit(&self) -> Option<Size<Pixels>> {
        Some(self.preferred.min(&self.bounds?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_requires_bounds_and_never_exceeds_them() {
        let mut startup = StartupSize::new(size(px(1500.), px(1000.)));
        assert_eq!(startup.fit(), None);

        startup.set_bounds(2000, 1400);
        assert_eq!(startup.fit(), Some(size(px(1500.), px(1000.))));

        startup.set_bounds(1200, 1100);
        assert_eq!(startup.fit(), Some(size(px(1200.), px(1000.))));

        startup.set_bounds(1600, 800);
        assert_eq!(startup.fit(), Some(size(px(1500.), px(800.))));

        startup.set_bounds(0, 0);
        assert_eq!(startup.fit(), None);
    }
}
