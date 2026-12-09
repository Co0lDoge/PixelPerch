//! Pure layout of one dock: Start and the app icons, a divider, then the
//! "^" button, tray icons, battery and clock.
//!
//! A dock lays out along its length: left to right on a bottom or top
//! dock, top to bottom on a left or right one. Below, "along" sizes are
//! measured that way; every cell spans the dock's full thickness, and
//! positions are relative to the dock's own corner.

use crate::layout::RectF;

/// Space before the first cell and after the last.
pub const DOCK_PAD: f32 = 6.0;
pub const BUTTON_W: f32 = 36.0;
/// The slot holding the thin line between the apps and the rest.
pub const DIVIDER: f32 = 13.0;
pub const CHEVRON_W: f32 = 26.0;
pub const TRAY_W: f32 = 30.0;
/// Battery icon and percentage, side by side (stacked on a vertical dock).
pub const BATTERY_LEN: f32 = 62.0;
pub const BATTERY_LEN_V: f32 = 40.0;
/// Time over date (the short two-line clock on a vertical dock).
pub const CLOCK_LEN: f32 = 74.0;
pub const CLOCK_LEN_V: f32 = 40.0;

/// Where everything on one dock goes (DIPs, from the dock's corner).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DockParts {
    /// The dock's length.
    pub len: f32,
    pub start: Option<RectF>,
    /// None when it's switched off.
    pub search: Option<RectF>,
    pub tasks: Vec<RectF>,
    /// Shown when not every app fits; lists the rest.
    pub more: Option<RectF>,
    pub divider: RectF,
    /// The "^" button for tray icons kept off the dock.
    pub chevron: Option<RectF>,
    pub tray: Vec<RectF>,
    /// None on a PC without a microphone, or when it's switched off.
    pub mic: Option<RectF>,
    /// None on a PC without a battery.
    pub battery: Option<RectF>,
    /// Only when it's switched on (the notch shows the time too).
    pub clock: Option<RectF>,
}

/// What a dock holds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contents {
    pub start: bool,
    pub search: bool,
    pub tasks: usize,
    pub tray: usize,
    pub chevron: bool,
    pub mic: bool,
    pub battery: bool,
    pub clock: bool,
}

/// Lays out a dock `thick` DIPs thick that may be at most `max_len` long.
pub fn layout_dock(thick: f32, max_len: f32, vertical: bool, icon_scale: f32, contents: Contents) -> DockParts {
    let Contents { start, search, tasks, tray, chevron, mic, battery, clock } = contents;
    if !start && !search && tasks == 0 && tray == 0 && !chevron && !mic && !battery && !clock {
        return DockParts::default();
    }
    let cell = |at: f32, size: f32| {
        if vertical { RectF { x: 0.0, y: at, w: thick, h: size } } else { RectF { x: at, y: 0.0, w: size, h: thick } }
    };
    let button_w = (BUTTON_W * icon_scale).round();
    let chevron_w = (CHEVRON_W * icon_scale).round();
    let tray_w = (TRAY_W * icon_scale).round();
    let (battery_len, clock_len) = if vertical { (BATTERY_LEN_V, CLOCK_LEN_V) } else { (BATTERY_LEN, CLOCK_LEN) };
    let battery_len = if battery { battery_len } else { 0.0 };
    let clock_len = if clock { clock_len } else { 0.0 };
    // With only one side present, there is nothing to divide.
    let divider_len = if start && (tray > 0 || chevron || mic || battery || clock) { DIVIDER } else { 0.0 };
    let start_len = if start { button_w } else { 0.0 };
    let search_len = if search { button_w } else { 0.0 };
    let mic_len = if mic { tray_w } else { 0.0 };
    let tail = divider_len + if chevron { chevron_w } else { 0.0 } + tray_w * tray as f32 + mic_len + battery_len + clock_len;
    let fixed = DOCK_PAD + start_len + search_len + tail + DOCK_PAD;

    // When the apps don't fit, keep a slot for "more".
    let (shown, more) = if tasks == 0 || fixed + button_w * tasks as f32 <= max_len {
        (tasks, false)
    } else {
        ((((max_len - fixed - button_w) / button_w).floor().max(0.0) as usize).min(tasks), true)
    };

    let mut at = DOCK_PAD;
    let mut take = |size: f32| {
        let r = cell(at, size);
        at += size;
        r
    };
    let start = start.then(|| take(start_len));
    let search = search.then(|| take(search_len));
    let task_cells = (0..shown).map(|_| take(button_w)).collect();
    let more = more.then(|| take(button_w));
    let divider = take(divider_len);
    let chevron = chevron.then(|| take(chevron_w));
    let tray_cells = (0..tray).map(|_| take(tray_w)).collect();
    let mic = mic.then(|| take(mic_len));
    let battery = battery.then(|| take(battery_len));
    let clock = clock.then(|| take(clock_len));
    DockParts { len: at + DOCK_PAD, start, search, tasks: task_cells, more, divider, chevron, tray: tray_cells, mic, battery, clock }
}

impl DockParts {
    /// The same parts with every cell moved by (`dx`, `dy`): from the dock's
    /// corner to its place in a larger window.
    pub fn moved(&self, dx: f32, dy: f32) -> DockParts {
        let m = |r: RectF| RectF { x: r.x + dx, y: r.y + dy, ..r };
        DockParts {
            len: self.len,
            start: self.start.map(m),
            search: self.search.map(m),
            tasks: self.tasks.iter().copied().map(m).collect(),
            more: self.more.map(m),
            divider: m(self.divider),
            chevron: self.chevron.map(m),
            tray: self.tray.iter().copied().map(m).collect(),
            mic: self.mic.map(m),
            battery: self.battery.map(m),
            clock: self.clock.map(m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Just Start, the battery and the clock.
    const ENDS: Contents = Contents { start: true, search: false, tasks: 0, tray: 0, chevron: false, mic: false, battery: true, clock: true };

    #[test]
    fn dock_is_as_long_as_its_contents() {
        let all = Contents { start: true, search: false, tasks: 3, tray: 1, chevron: true, mic: true, battery: true, clock: true };
        let p = layout_dock(48.0, 1536.0, false, 1.0, all);
        assert_eq!(p.len, 391.0);
        assert_eq!((p.start.map(|s| s.x), p.tasks[2].x, p.divider.x, p.clock.map(|c| c.x)), (Some(6.0), 114.0, 150.0, Some(311.0)));
        // The microphone sits between the tray icons and the battery.
        assert_eq!(p.mic.map(|m| (m.x, m.w)), Some((219.0, TRAY_W)));
        // Without the clock it ends after the battery.
        let p = layout_dock(48.0, 1536.0, false, 1.0, Contents { clock: false, ..all });
        assert_eq!((p.len, p.clock), (317.0, None));
        let p = layout_dock(48.0, 1536.0, false, 1.0, Contents { mic: false, ..all });
        assert_eq!((p.len, p.mic), (361.0, None));
    }

    #[test]
    fn search_comes_right_after_start_and_the_apps_make_room() {
        let p = layout_dock(48.0, 1536.0, false, 1.0, Contents { search: true, tasks: 2, ..ENDS });
        let without = layout_dock(48.0, 1536.0, false, 1.0, Contents { tasks: 2, ..ENDS });
        assert_eq!((p.search.map(|s| s.x), p.tasks[0].x, p.len), (Some(42.0), 78.0, without.len + BUTTON_W));
        assert_eq!(p.moved(10.0, 0.0).search.map(|s| s.x), Some(52.0));
        // A full dock still ends at the side.
        let p = layout_dock(48.0, 600.0, false, 1.0, Contents { search: true, tasks: 30, ..ENDS });
        assert!(p.len <= 600.0 && p.more.is_some());
    }

    #[test]
    fn with_only_apps_there_is_no_divider() {
        let p = layout_dock(48.0, 1536.0, false, 1.0, Contents { start: true, tasks: 1, ..Contents::default() });
        assert_eq!((p.divider.w, p.len), (0.0, 84.0));
    }

    #[test]
    fn crowded_dock_stops_at_the_side_and_shows_more() {
        let p = layout_dock(48.0, 600.0, false, 1.0, Contents { tasks: 30, ..ENDS });
        assert!(p.len <= 600.0 && p.more.is_some() && p.tasks.len() < 30);
    }

    #[test]
    fn vertical_dock_runs_top_to_bottom() {
        let p = layout_dock(48.0, 864.0, true, 1.0, Contents { tasks: 2, ..ENDS });
        assert_eq!(p.start, Some(RectF { x: 0.0, y: 6.0, w: 48.0, h: 36.0 }));
        assert_eq!((p.battery.map(|b| b.h), p.clock.map(|c| c.h), p.len), (Some(40.0), Some(40.0), 213.0));
    }

    #[test]
    fn no_battery_means_no_battery_cell() {
        assert!(layout_dock(48.0, 1536.0, false, 1.0, Contents { start: true, ..Contents::default() }).battery.is_none());
    }

    #[test]
    fn moved_parts_keep_their_sizes() {
        let p = layout_dock(48.0, 1536.0, false, 1.0, Contents { tasks: 1, ..ENDS });
        let m = p.moved(10.0, 2.0);
        assert_eq!(m.start, Some(RectF { x: 16.0, y: 2.0, w: 36.0, h: 48.0 }));
        assert_eq!((m.tasks[0].x, m.len), (52.0, p.len));
        assert_eq!((m.battery.map(|b| b.x), m.clock.map(|c| c.x)), (p.battery.map(|b| b.x + 10.0), p.clock.map(|c| c.x + 10.0)));
    }

    #[test]
    fn zero_tasks_still_place_the_start_button() {
        assert_eq!(layout_dock(48.0, 1536.0, false, 1.0, ENDS).start.map(|s| s.w), Some(36.0));
    }

    #[test]
    fn icon_scale_grows_icon_cells_but_keeps_text_cells() {
        let p = layout_dock(48.0, 1536.0, false, 1.5, Contents { tasks: 1, tray: 1, chevron: true, mic: true, ..ENDS });
        assert_eq!(p.start.map(|s| s.w), Some(54.0));
        assert_eq!(p.tasks[0].w, 54.0);
        assert_eq!(p.chevron.map(|c| c.w), Some(39.0));
        assert_eq!(p.tray[0].w, 45.0);
        assert_eq!(p.mic.map(|m| m.w), Some(45.0));
        assert_eq!(p.clock.map(|c| c.w), Some(CLOCK_LEN));
    }

    #[test]
    fn controls_only_dock_has_no_start_or_divider_and_empty_is_zero() {
        let controls = layout_dock(48.0, 1536.0, false, 1.0, Contents { tray: 1, clock: true, ..Contents::default() });
        assert_eq!((controls.start, controls.divider.w, controls.len), (None, 0.0, DOCK_PAD + TRAY_W + CLOCK_LEN + DOCK_PAD));
        let empty = layout_dock(48.0, 1536.0, false, 1.0, Contents::default());
        assert_eq!((empty.len, empty.start, empty.clock), (0.0, None, None));
    }
}
