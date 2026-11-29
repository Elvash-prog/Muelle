//! Scale effect, macOS's alternative to the genie: the window shrinks as a
//! whole, keeping its proportions, into its dock slot.

use crate::genie::Edges;

/// A window shrinking from `window` into `target` (screen rectangles).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub window: Edges,
    /// The window's proportions fitted inside the slot and centered in it.
    pub target: Edges,
}

impl Scale {
    #[must_use]
    pub fn new(window: Edges, slot: Edges) -> Self {
        Self {
            window,
            target: fit(window, slot),
        }
    }

    /// Eased progress: slow at both ends, as the system's own animations.
    #[must_use]
    pub fn ease(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        }
    }

    /// Where the window is at eased progress `p` (0 = window, 1 = slot).
    #[must_use]
    pub fn at(&self, p: f32) -> Edges {
        let mix = |a: f32, b: f32| a + (b - a) * p;
        Edges {
            left: mix(self.window.left, self.target.left),
            top: mix(self.window.top, self.target.top),
            right: mix(self.window.right, self.target.right),
            bottom: mix(self.window.bottom, self.target.bottom),
        }
    }
}

/// `window`'s proportions, as large as fits in `slot`, centered in it.
fn fit(window: Edges, slot: Edges) -> Edges {
    let (width, height) = (
        (window.right - window.left).max(1.0),
        (window.bottom - window.top).max(1.0),
    );
    let (room_width, room_height) = (
        (slot.right - slot.left).max(0.0),
        (slot.bottom - slot.top).max(0.0),
    );
    let factor = (room_width / width).min(room_height / height);
    let (fit_width, fit_height) = (width * factor, height * factor);
    let left = slot.left + (room_width - fit_width) / 2.0;
    let top = slot.top + (room_height - fit_height) / 2.0;
    Edges {
        left,
        top,
        right: left + fit_width,
        bottom: top + fit_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edges(left: f32, top: f32, right: f32, bottom: f32) -> Edges {
        Edges {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn a_wide_window_lands_centered_in_its_slot_with_its_proportions() {
        let scale = Scale::new(
            edges(100.0, 100.0, 900.0, 500.0),
            edges(1000.0, 1000.0, 1060.0, 1060.0),
        );
        let target = scale.target;
        assert!((target.right - target.left - 60.0).abs() < 1e-3);
        assert!((target.bottom - target.top - 30.0).abs() < 1e-3);
        assert!((target.top - 1015.0).abs() < 1e-3);
        assert!((target.left - 1000.0).abs() < 1e-3);
    }

    #[test]
    fn a_tall_window_fits_the_slot_height() {
        let target = Scale::new(edges(0.0, 0.0, 300.0, 900.0), edges(0.0, 0.0, 60.0, 60.0)).target;
        assert!((target.bottom - target.top - 60.0).abs() < 1e-3);
        assert!((target.right - target.left - 20.0).abs() < 1e-3);
        assert!((target.left - 20.0).abs() < 1e-3);
    }

    #[test]
    fn it_starts_at_the_window_and_ends_at_the_slot() {
        let window = edges(10.0, 20.0, 410.0, 320.0);
        let scale = Scale::new(window, edges(500.0, 900.0, 548.0, 948.0));
        assert_eq!(scale.at(Scale::ease(0.0)), window);
        assert_eq!(scale.at(Scale::ease(1.0)), scale.target);
    }

    #[test]
    fn easing_is_monotonic_and_symmetric() {
        let mut last = 0.0;
        for step in 0..=100 {
            let t = step as f32 / 100.0;
            let p = Scale::ease(t);
            assert!(p >= last);
            assert!((p + Scale::ease(1.0 - t) - 1.0).abs() < 1e-5);
            last = p;
        }
        assert_eq!(Scale::ease(-1.0), 0.0);
        assert_eq!(Scale::ease(2.0), 1.0);
    }

    #[test]
    fn an_empty_slot_collapses_to_its_center_without_nan() {
        let target =
            Scale::new(edges(0.0, 0.0, 100.0, 100.0), edges(50.0, 50.0, 50.0, 50.0)).target;
        assert_eq!(target, edges(50.0, 50.0, 50.0, 50.0));
    }
}
