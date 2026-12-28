//! `LARP_TEXTURE_POLICY`: how much card memory the kept-mip cache may hold.
//! Read once. Default `vram`; `off` or `0` restores the fixed cap.
//! `LARP_KEPT_MIPS_MB` still wins. Cards with a budget under 10 GiB keep the
//! old cap. Ported from Tequila v0.7.2 (GPL-3.0-or-later), without its
//! `full` upgrade allowance.

use std::sync::OnceLock;

/// The policy, from `LARP_TEXTURE_POLICY`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Off,
    Vram,
}

impl Policy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Vram => "vram",
        }
    }
}

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// Parse a raw value; `None` for one that names no policy.
fn parse(value: Option<&str>) -> Option<Policy> {
    let Some(value) = value else {
        return Some(Policy::Vram);
    };
    let v = value.trim();
    if v == "0" || v.eq_ignore_ascii_case("off") {
        Some(Policy::Off)
    } else if v.is_empty() || v == "1" || v.eq_ignore_ascii_case("vram") {
        Some(Policy::Vram)
    } else {
        None
    }
}

/// The policy in force, read once.
pub fn policy() -> Policy {
    static POLICY: OnceLock<Policy> = OnceLock::new();
    *POLICY.get_or_init(|| {
        let raw = std::env::var("LARP_TEXTURE_POLICY").ok();
        let policy = parse(raw.as_deref()).unwrap_or_else(|| {
            tracing::warn!("LARP_TEXTURE_POLICY: {raw:?} is neither off nor vram; read as vram");
            Policy::Vram
        });
        if policy != Policy::Off {
            tracing::info!(policy = policy.name(), "texture policy");
        }
        policy
    })
}

/// Whether the kept-mip cache follows the card's budget.
pub fn vram() -> bool {
    policy() == Policy::Vram
}

/// Card memory left untouched for the driver, ray-tracing acceleration
/// structures and the swap chain, on top of the engine's own reserves:
/// 1/16 of the budget, between 512 MiB and 1.5 GiB (1 GiB on a 16 GB card).
pub fn headroom(budget: u64) -> u64 {
    (budget / 16).clamp(512 * MIB, 3 * GIB / 2)
}

/// The most the kept-mip cache may hold under the policy: 3/16 of the budget,
/// at most 4 GiB (3 GiB at a 16 GiB budget). Budgets under 10 GiB keep
/// `base`, the old cap.
pub fn kept_ceiling(budget: u64, base: u64) -> u64 {
    if budget < 10 * GIB {
        return base;
    }
    (budget / 16 * 3).min(4 * GIB).max(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_defaults_to_vram() {
        assert_eq!(parse(None), Some(Policy::Vram));
        assert_eq!(parse(Some("vram")), Some(Policy::Vram));
        assert_eq!(parse(Some("off")), Some(Policy::Off));
        assert_eq!(parse(Some("0")), Some(Policy::Off));
        assert_eq!(parse(Some("full")), None);
    }

    #[test]
    fn headroom_is_bounded() {
        assert_eq!(headroom(4 * GIB), 512 * MIB);
        assert_eq!(headroom(16 * GIB), GIB);
        assert_eq!(headroom(24 * GIB), 3 * GIB / 2);
        assert_eq!(headroom(48 * GIB), 3 * GIB / 2);
    }

    #[test]
    fn kept_ceiling_grows_only_on_large_cards() {
        let base = 512 * MIB;
        assert_eq!(kept_ceiling(8 * GIB, base), base);
        assert_eq!(kept_ceiling(16 * GIB, base), 3 * GIB);
        assert_eq!(kept_ceiling(24 * GIB, base), 4 * GIB);
        assert_eq!(kept_ceiling(12 * GIB, 4 * GIB), 4 * GIB);
    }
}
