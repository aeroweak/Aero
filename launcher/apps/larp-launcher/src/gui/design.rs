use larp_ui::theme::{Rgba, vd};

pub(super) const WHITE: Rgba = Rgba::hex(0xffffff);
pub(super) const SUB: Rgba = Rgba::hex(0xc8c8c8);
pub(super) const MUTED: Rgba = Rgba::hex(0x909090);
pub(super) const SLIDER_TRACK: Rgba = Rgba::hex(0x4a4a4a);
pub(super) const MOD_ON: Rgba = Rgba::hex(0xffffff);
pub(super) const MOD_TAG: Rgba = Rgba::hex(0xb8b8b8);
pub(super) const CYAN: Rgba = Rgba::hex(0xffffff);
pub(super) const GREEN: Rgba = Rgba::hex(0xe6e6e6);
pub(super) const PINK: Rgba = Rgba::hex(0xb5b5b5);
pub(super) const AMBER: Rgba = Rgba::hex(0xd4d4d4);
pub(super) const DARK: Rgba = Rgba::hex(0x000000);

pub(super) const BASE: Rgba = Rgba::hex(0x050505);
pub(super) const PANEL: Rgba = Rgba::hex(0x111111);
pub(super) const RAISED: Rgba = Rgba::hex(0x1c1c1c);
pub(super) const HOVER: Rgba = Rgba::hex(0x282828);
pub(super) const LINE: Rgba = Rgba::hex(0x363636);
pub(super) const SELECTED: Rgba = Rgba::hex(0x222222);
pub(super) const INFO: Rgba = Rgba::hex(0x1a1a1a);
pub(super) const CAUTION: Rgba = Rgba::hex(0x202020);
pub(super) const ALERT: Rgba = Rgba::hex(0x262626);

pub(super) const DISABLED_FILL: Rgba = Rgba::hex(0x0c0c0c);
pub(super) const DISABLED_LINE: Rgba = Rgba::hex(0x222222);
pub(super) const DISABLED_TEXT: Rgba = Rgba::hex(0x666666);

pub(super) const BRONZE: Rgba = Rgba::hex(0x9a9a9a);
pub(super) const SILVER: Rgba = Rgba::hex(0xc8c8c8);
pub(super) const GOLD: Rgba = Rgba::hex(0xf2f2f2);

pub(super) const GRAD: [Rgba; 3] = [WHITE, Rgba::hex(0xe5e5e5), Rgba::hex(0xcccccc)];

pub(super) const RADIUS_SM: f32 = 8.;
pub(super) const RADIUS_MD: f32 = 12.;
pub(super) const RADIUS_LG: f32 = 16.;
pub(super) const ROUND: f32 = vd::RADIUS_PILL;

pub(super) const BTN_SM: f32 = 30.;
pub(super) const BTN_MD: f32 = 40.;
pub(super) const BTN_LG: f32 = 56.;

pub(super) const MODS_ROW_H: f32 = 60.;
pub(super) const MODS_ROW_STRIDE: f32 = MODS_ROW_H + 5.;
pub(super) const TOOL_TILE_H: f32 = 68.;
pub(super) const TOOL_ROW_H: f32 = 44.;
pub(super) const SETUP_DETAIL_H: f32 = 104.;
pub(super) const SETUP_CHECK_H: f32 = 70.;
pub(super) const SCROLL_FADE_H: f32 = 20.;
pub(super) const SCROLL_THUMB_MIN: f32 = 24.;
pub(super) const SLIDER_RING: f32 = 26.;
pub(super) const SCROLL_WIDTH: f32 = 5.;
pub(super) const TOAST_GAP: f32 = 20.;
pub(super) const HEADER_H: f32 = 80.;

pub(super) fn button_radius(height: f32) -> f32 {
    if height <= 34. { RADIUS_SM } else { RADIUS_MD }
}

pub(super) mod font {
    use larp_ui::theme::TypeToken;

    const fn token(size: f32, line: f32) -> TypeToken {
        TypeToken {
            size,
            line,
            semibold: true,
        }
    }

    pub(crate) const DISPLAY: TypeToken = token(44., 56.);
    pub(crate) const TITLE: TypeToken = token(28., 36.);
    pub(crate) const HEADING: TypeToken = token(20., 28.);
    pub(crate) const BODY: TypeToken = token(17.5, 24.);
    pub(crate) const LABEL: TypeToken = token(16., 22.);
    pub(crate) const CAPTION: TypeToken = token(14.5, 20.);

    pub(crate) const BODY_REG: TypeToken = TypeToken {
        size: 16.5,
        semibold: false,
        ..BODY
    };
    pub(crate) const LABEL_REG: TypeToken = TypeToken {
        size: 15.,
        semibold: false,
        ..LABEL
    };
    pub(crate) const CAPTION_REG: TypeToken = TypeToken {
        semibold: false,
        ..CAPTION
    };
}
