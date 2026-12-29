//! The one setup this fork installs: ReShade with add-on support, the RenoDX
//! DLSS 5 add-on (`renodx-dlss5.addon64`), and the DLSS 5 model
//! (`nvngx_dlssnr.dll`).
//!
//! The RenoDX add-on hooks a game's own DLSS calls. It does not invent a DLSS
//! contract for a game that has none, so this fork only offers that path in a
//! 64-bit DirectX 11 or DirectX 12 game that already ships DLSS. OptiScaler,
//! DLSS5-Feeder, LumeniteFX, the standalone AIO, ShortFuse's add-on, RTX
//! Encore and the multi-frame-generation unlockers are other engines; the
//! RenoDX add-on does not load any of them.

use std::fs;

use crate::game::{self, Api, GameStatus, Mode};
use crate::installer::{self, Consumer, Engine};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub engine: Engine,
    pub consumer: Consumer,
    /// A pinned DLSS 5 add-on build; `None` is the newest one.
    pub addon_tag: Option<&'static str>,
}

const DLSS5_NEWEST: Setup = Setup {
    engine: Engine::ReShade,
    consumer: Consumer::Dlss5,
    addon_tag: None,
};
const DLSS5_STEADY: Setup = Setup {
    engine: Engine::ReShade,
    consumer: Consumer::Dlss5,
    addon_tag: Some(installer::RENODX_STEADY_TAG),
};
const DLSS5_CLASSIC: Setup = Setup {
    engine: Engine::ReShade,
    consumer: Consumer::Dlss5,
    addon_tag: Some(installer::RENODX_CLASSIC_TAG),
};

/// Why this game cannot take the ReShade + RenoDX path, when that is the case.
pub fn unsupported_reason(st: &GameStatus) -> Option<String> {
    if st.amd() {
        return Some(
            "This tool installs the RenoDX DLSS 5 add-on, which runs on NVIDIA RTX cards. \
             AMD cards have no NGX, so this path cannot run here."
                .into(),
        );
    }
    if st.is32() {
        return Some(
            "32-bit games cannot load the 64-bit RenoDX DLSS 5 add-on. This tool only \
             installs into 64-bit games that already have DLSS."
                .into(),
        );
    }
    if let Some(p) = st.reshade_engine_problem() {
        return Some(p);
    }
    if matches!(st.api, Api::Dx9 | Api::Dx10) {
        return Some(format!(
            "This game is {}. The RenoDX DLSS 5 add-on needs a DirectX 11 or DirectX 12 \
             game that already has DLSS.",
            st.api.label()
        ));
    }
    if st.mode != Mode::Native {
        return Some(
            "This game has no DLSS of its own. The RenoDX DLSS 5 add-on hooks a game's \
             own DLSS calls, so this tool only installs into games that already ship DLSS."
                .into(),
        );
    }
    if other_engine_present(st) {
        return Some(
            "This game still has another DLSS 5 setup (OptiScaler, the AIO, RTX Encore, \
             or a multi-frame-generation unlock). Press Remove, then Install."
                .into(),
        );
    }
    None
}

fn other_engine_present(st: &GameStatus) -> bool {
    st.opti || st.aio || st.encore || st.rtxmfg || st.mfg_only || st.upstream
}

/// Every setup this tool will install. One rung: the newest RenoDX DLSS 5
/// add-on. Empty when the game cannot take that path.
pub fn ladder(st: &GameStatus) -> Vec<Setup> {
    if unsupported_reason(st).is_some() {
        Vec::new()
    } else {
        vec![DLSS5_NEWEST]
    }
}

/// What this tool has in the game folder now, as a setup. `None` when nothing
/// of ours is there, or when another engine is in the folder.
pub fn installed(st: &GameStatus) -> Option<Setup> {
    if other_engine_present(st) || !st.reshade || !st.dlss5_addon {
        return None;
    }
    let tag = fs::read_to_string(st.consumer_dir().join(game::DLSS5_ADDON_MARKER))
        .ok()
        .map(|t| t.trim().to_owned());
    Some(match tag.as_deref() {
        Some(t) if t == installer::RENODX_CLASSIC_TAG => DLSS5_CLASSIC,
        Some(t) if t == installer::RENODX_STEADY_TAG => DLSS5_STEADY,
        Some(_) => DLSS5_NEWEST,
        // No tag recorded: from when 4.70 was the default.
        None => DLSS5_STEADY,
    })
}

/// A leftover setup this fork will not refresh in place. A ShortFuse add-on
/// is not in this list: Install replaces it with the DLSS 5 add-on.
pub fn hand_chosen(st: &GameStatus) -> bool {
    other_engine_present(st) || st.rtxmfg_with
}

/// ShortFuse was the default before the original tool's 0.14.3. This fork
/// always installs the DLSS 5 add-on, so a leftover ShortFuse copy is stale.
pub fn legacy_default_sf(st: &GameStatus) -> bool {
    st.sf && !st.dlss5_addon && ladder(st).first() == Some(&DLSS5_NEWEST)
}

/// What Update would change: the components with a newer build, and a move
/// off a leftover ShortFuse add-on.
pub fn stale(st: &GameStatus, latest: &installer::Latest) -> Vec<String> {
    let mut v = installer::stale_components(st.game_dir(), latest);
    if legacy_default_sf(st) {
        v.push(format!(
            "ShortFuse's add-on \u{2192} DLSS 5 add-on {} (this fork's only add-on)",
            latest
                .dlss5_pre
                .as_deref()
                .or(latest.dlss5.as_deref())
                .unwrap_or("newest build")
                .trim_start_matches(installer::DLSS5_PREFIX)
        ));
    }
    v
}

pub fn level(st: &GameStatus) -> usize {
    let l = ladder(st);
    installed(st)
        .and_then(|s| l.iter().position(|x| *x == s))
        .unwrap_or(0)
}

/// For a leftover setup, what it is, in words.
pub fn hand_label(st: &GameStatus) -> Option<String> {
    if !hand_chosen(st) {
        return None;
    }
    Some(if st.mfg_only {
        "RTX 40 MFG add-on only (no DLSS 5)".to_owned()
    } else if st.rtxmfg || st.rtxmfg_with {
        "Universal RTXMFG".to_owned()
    } else if st.upstream {
        "ReShade + Neural Upstream".to_owned()
    } else if st.aio && !st.opti {
        "ReShade + standalone AIO".to_owned()
    } else if st.opti {
        "OptiScaler".to_owned()
    } else if st.encore {
        "RTX Encore".to_owned()
    } else if st.sf && !st.dlss5_addon {
        "ReShade + ShortFuse's DLSS add-on".to_owned()
    } else {
        "another setup".to_owned()
    })
}

/// The setup for this game now.
pub fn current(st: &GameStatus) -> Option<Setup> {
    if hand_chosen(st) {
        return None;
    }
    ladder(st).get(level(st)).copied()
}

/// This fork has a single setup, so there is never a next one.
pub fn next(_st: &GameStatus) -> Option<(usize, Setup)> {
    None
}

/// This fork has a single setup, so there is never a previous one.
pub fn previous(_st: &GameStatus) -> Option<(usize, Setup)> {
    None
}

/// The consumer and add-on build values a setup puts in the environment the
/// install steps read.
pub fn env_values(s: &Setup) -> (&'static str, Option<&'static str>) {
    (
        match s.consumer {
            Consumer::ShortFuse => "sf",
            Consumer::Dlss5 => "dlss5",
        },
        s.addon_tag,
    )
}

/// Hand a setup to the installer through the environment; the engine is
/// returned for the caller. `picked` is the picker's own choice: its build
/// pin may give way to the driver-fault fallback (#69). A build the user
/// chose holds.
pub fn apply(s: &Setup, picked: bool) -> Engine {
    let (consumer, tag) = env_values(s);
    std::env::set_var(installer::CONSUMER_ENV, consumer);
    match tag {
        Some(t) => std::env::set_var(installer::RENODX_TAG_ENV, t),
        None => std::env::remove_var(installer::RENODX_TAG_ENV),
    }
    if picked {
        std::env::set_var(installer::RENODX_TAG_SOFT_ENV, "1");
    } else {
        std::env::remove_var(installer::RENODX_TAG_SOFT_ENV);
    }
    s.engine
}

/// Forget any setup handed over earlier, so the next game does not inherit it.
pub fn clear() {
    std::env::remove_var(installer::CONSUMER_ENV);
    std::env::remove_var(installer::RENODX_TAG_ENV);
    std::env::remove_var(installer::RENODX_TAG_SOFT_ENV);
}

/// What the setup is, in words.
pub fn label(s: &Setup) -> String {
    match s.addon_tag {
        None => "ReShade + RenoDX DLSS 5 add-on (newest build)".to_owned(),
        Some(t) => format!(
            "ReShade + RenoDX DLSS 5 add-on {}",
            t.trim_start_matches(installer::DLSS5_PREFIX)
        ),
    }
}

/// Why this game gets it: the facts the choice was built from.
pub fn reason(st: &GameStatus) -> String {
    if let Some(why) = unsupported_reason(st) {
        return why;
    }
    let mut parts = vec![
        "the game has its own DLSS".to_owned(),
        st.api.label().to_owned(),
        "ReShade + RenoDX DLSS 5 add-on".to_owned(),
    ];
    if let Some((_, tier)) = &st.gpu {
        parts.push(tier.label().to_owned());
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{stub_status, Api, Mode};

    fn native(dir: &std::path::Path) -> GameStatus {
        let mut st = stub_status(Mode::Native, Api::Dx12);
        st.exe = dir.join("game.exe");
        st
    }

    #[test]
    fn a_radeon_gets_nothing() {
        let t = tempfile::tempdir().unwrap();
        let mut st = native(t.path());
        st.gpu = Some((
            crate::gpu::Gpu {
                name: "AMD Radeon RX 9070 XT".into(),
                vendor: "Advanced Micro Devices, Inc.".into(),
            },
            crate::gpu::Tier::Amd,
        ));
        assert!(ladder(&st).is_empty());
        assert!(unsupported_reason(&st).unwrap().contains("AMD"));
    }

    #[test]
    fn a_fresh_game_with_its_own_dlss_gets_the_newest_dlss5_addon() {
        let t = tempfile::tempdir().unwrap();
        let st = native(t.path());
        assert_eq!(ladder(&st), vec![DLSS5_NEWEST]);
        assert_eq!(current(&st), Some(DLSS5_NEWEST));
        assert_eq!(next(&st), None);
        assert_eq!(previous(&st), None);
    }

    /// What is in the folder decides the recorded build, so Install and Update
    /// refresh the build a user is on instead of moving it.
    #[test]
    fn an_existing_install_stays_on_the_build_it_has() {
        let t = tempfile::tempdir().unwrap();
        let mut st = native(t.path());
        st.reshade = true;
        st.dlss5_addon = true;
        // No tag recorded: from when 4.70 was the default.
        assert_eq!(installed(&st), Some(DLSS5_STEADY));
        let m = t.path().join(game::DLSS5_ADDON_MARKER);
        fs::write(&m, installer::RENODX_CLASSIC_TAG).unwrap();
        assert_eq!(installed(&st), Some(DLSS5_CLASSIC));
        fs::write(&m, "renodx-dlss5-6.5.3").unwrap();
        assert_eq!(installed(&st), Some(DLSS5_NEWEST));
        assert_eq!(current(&st), Some(DLSS5_NEWEST));
        assert_eq!(next(&st), None);
    }

    #[test]
    fn leftover_shortfuse_is_stale_and_install_moves_to_dlss5() {
        let t = tempfile::tempdir().unwrap();
        let mut st = native(t.path());
        st.reshade = true;
        st.sf = true;
        assert!(legacy_default_sf(&st));
        assert!(!hand_chosen(&st));
        assert_eq!(current(&st), Some(DLSS5_NEWEST));
        assert!(stale(&st, &installer::Latest::default())
            .iter()
            .any(|l| l.contains("ShortFuse's add-on")));
    }

    #[test]
    fn a_hand_picked_setup_is_named() {
        let t = tempfile::tempdir().unwrap();
        let mut st = native(t.path());
        assert_eq!(hand_label(&st), None);
        st.upstream = true;
        assert_eq!(
            hand_label(&st).as_deref(),
            Some("ReShade + Neural Upstream")
        );
        assert!(unsupported_reason(&st).unwrap().contains("Remove"));
    }

    #[test]
    fn games_without_dlss_32_bit_and_vulkan_are_refused() {
        let t = tempfile::tempdir().unwrap();
        let mut st = stub_status(Mode::Feeder, Api::Dx11);
        st.exe = t.path().join("game.exe");
        assert!(ladder(&st).is_empty());
        assert!(unsupported_reason(&st).unwrap().contains("no DLSS"));
        st.mode = Mode::Native;
        st.bitness = 32;
        assert!(ladder(&st).is_empty());
        st.bitness = 64;
        st.api = Api::Vulkan;
        assert!(ladder(&st).is_empty());
        assert_eq!(current(&st), None);
    }

    #[test]
    fn optiscaler_and_aio_must_be_removed_first() {
        let t = tempfile::tempdir().unwrap();
        let mut st = native(t.path());
        assert!(!hand_chosen(&st));
        st.opti = true;
        assert!(hand_chosen(&st));
        assert!(ladder(&st).is_empty());
        st.opti = false;
        st.aio = true;
        assert!(hand_chosen(&st));
        assert_eq!(current(&st), None);
    }

    #[test]
    fn env_values_name_the_consumer_and_the_build() {
        assert_eq!(
            env_values(&DLSS5_STEADY),
            ("dlss5", Some(installer::RENODX_STEADY_TAG))
        );
        assert_eq!(env_values(&DLSS5_NEWEST), ("dlss5", None));
    }
}
