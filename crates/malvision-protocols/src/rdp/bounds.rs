use crate::rdp::config::RdpHostBounds;

/// Tracks last applied integer Win32 bounds & visibility to deduplicate `SetWindowPos` calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RdpBoundsTracker {
    last_bounds: Option<RdpHostBounds>,
    last_visible: bool,
}

impl RdpBoundsTracker {
    #[must_use]
    pub const fn normalize(bounds: RdpHostBounds) -> RdpHostBounds {
        let width = if bounds.width < 50 { 50 } else { bounds.width };
        let height = if bounds.height < 50 {
            50
        } else {
            bounds.height
        };
        RdpHostBounds {
            x: bounds.x,
            y: bounds.y,
            width,
            height,
        }
    }

    #[must_use]
    pub const fn new(initial_bounds: RdpHostBounds, initial_visible: bool) -> Self {
        Self {
            last_bounds: Some(Self::normalize(initial_bounds)),
            last_visible: initial_visible,
        }
    }

    /// Returns `Some(normalized_bounds)` only when visibility or normalized coordinates changed.
    pub fn try_update(&mut self, bounds: RdpHostBounds, visible: bool) -> Option<RdpHostBounds> {
        let normalized = Self::normalize(bounds);
        if self.last_visible == visible && (!visible || self.last_bounds == Some(normalized)) {
            return None;
        }
        self.last_visible = visible;
        self.last_bounds = Some(normalized);
        Some(normalized)
    }

    /// Returns `true` if the surface transitioned from visible to hidden.
    pub fn try_hide(&mut self) -> bool {
        if !self.last_visible {
            return false;
        }
        self.last_visible = false;
        true
    }

    /// Unconditionally records new bounds & visibility (used after `SetParent` reparenting).
    pub fn force_set(&mut self, bounds: RdpHostBounds, visible: bool) -> RdpHostBounds {
        let normalized = Self::normalize(bounds);
        self.last_bounds = Some(normalized);
        self.last_visible = visible;
        normalized
    }

    #[must_use]
    pub const fn last_bounds(&self) -> Option<RdpHostBounds> {
        self.last_bounds
    }

    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.last_visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(x: i32, y: i32, width: i32, height: i32) -> RdpHostBounds {
        RdpHostBounds {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn deduplicates_identical_bounds_and_visibility() {
        let mut tracker = RdpBoundsTracker::new(b(10, 20, 800, 600), true);
        assert!(tracker.try_update(b(10, 20, 800, 600), true).is_none());
        assert_eq!(
            tracker.try_update(b(11, 20, 800, 600), true),
            Some(b(11, 20, 800, 600))
        );
        assert!(tracker.try_update(b(11, 20, 800, 600), true).is_none());
    }

    #[test]
    fn hides_idempotently_and_ignores_coords_while_hidden() {
        let mut tracker = RdpBoundsTracker::new(b(0, 0, 1024, 768), true);
        assert_eq!(
            tracker.try_update(b(0, 0, 1024, 768), false),
            Some(b(0, 0, 1024, 768))
        );
        assert!(!tracker.is_visible());
        assert!(tracker.try_update(b(50, 50, 900, 700), false).is_none());
        assert!(!tracker.try_hide());
        assert_eq!(
            tracker.try_update(b(50, 50, 900, 700), true),
            Some(b(50, 50, 900, 700))
        );
        assert!(tracker.is_visible());
        assert!(tracker.try_hide());
    }

    #[test]
    fn normalizes_tiny_dimensions_to_minimum_50() {
        let mut tracker = RdpBoundsTracker::new(b(0, 0, 10, 20), true);
        assert_eq!(tracker.last_bounds(), Some(b(0, 0, 50, 50)));
        assert!(tracker.try_update(b(0, 0, 30, 40), true).is_none());
    }
}
