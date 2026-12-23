use crate::host::Host;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Test,
    Lite,
    Standard,
    Full,
    Game,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    pub fps: u32,
    pub memory_limit: Option<u32>,
}

const TEST: Profile = Profile {
    width: 270,
    height: 480,
    dpi: 120,
    fps: 15,
    memory_limit: Some(2048),
};

const LITE: Profile = Profile {
    width: 540,
    height: 960,
    dpi: 240,
    fps: 24,
    memory_limit: Some(2048),
};

const STANDARD: Profile = Profile {
    width: 720,
    height: 1280,
    dpi: 320,
    fps: 30,
    memory_limit: Some(3072),
};

const FULL: Profile = Profile {
    width: 1080,
    height: 1920,
    dpi: 420,
    fps: 60,
    memory_limit: None,
};

const GAME: Profile = Profile {
    width: 960,
    height: 540,
    dpi: 160,
    fps: 60,
    memory_limit: Some(3072),
};

impl Tier {
    pub fn of(host: &Host) -> Tier {
        if host.mem_mb < 5500 || host.cores <= 2 {
            Tier::Lite
        } else if host.mem_mb < 12000 {
            Tier::Standard
        } else {
            Tier::Full
        }
    }

    pub fn parse(name: &str) -> Option<Tier> {
        [
            Tier::Test,
            Tier::Lite,
            Tier::Standard,
            Tier::Full,
            Tier::Game,
        ]
        .into_iter()
        .find(|tier| tier.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Tier::Test => "test",
            Tier::Lite => "lite",
            Tier::Standard => "standard",
            Tier::Full => "full",
            Tier::Game => "game",
        }
    }

    pub fn profile(self) -> Profile {
        match self {
            Tier::Test => TEST,
            Tier::Lite => LITE,
            Tier::Standard => STANDARD,
            Tier::Full => FULL,
            Tier::Game => GAME,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tier_of(mem_mb: u32, cores: usize) -> Tier {
        Tier::of(&Host {
            mem_mb,
            cores,
            gpu_driver: None,
            binder: true,
            ashmem: false,
        })
    }

    #[test]
    fn weak_machines_get_the_lite_tier() {
        assert_eq!(tier_of(5499, 8), Tier::Lite);
        assert_eq!(tier_of(32000, 2), Tier::Lite);
    }

    #[test]
    fn the_test_tier_is_only_chosen_by_name() {
        assert_eq!(Tier::parse("test"), Some(Tier::Test));
        assert_ne!(tier_of(1024, 1), Tier::Test);
    }

    #[test]
    fn the_test_tier_keeps_a_phone_sized_layout() {
        let profile = Tier::Test.profile();

        assert_eq!(profile.width * 160 / profile.dpi, 360);
        assert_eq!(profile.height * 160 / profile.dpi, 640);
    }

    #[test]
    fn the_game_tier_is_landscape_and_chosen_by_name() {
        let profile = Tier::Game.profile();

        assert_eq!(Tier::parse("game"), Some(Tier::Game));
        assert!(profile.width > profile.height);
        assert_eq!(
            (profile.width, profile.height, profile.dpi),
            (960, 540, 160)
        );
        assert_eq!((profile.fps, profile.memory_limit), (60, Some(3072)));
    }

    #[test]
    fn memory_separates_standard_from_full() {
        assert_eq!(tier_of(5500, 4), Tier::Standard);
        assert_eq!(tier_of(11999, 4), Tier::Standard);
        assert_eq!(tier_of(12000, 4), Tier::Full);
    }
}
