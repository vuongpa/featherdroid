use std::path::Path;

const EMULATOR_REPOSITORY: &str = "https://dl.google.com/android/repository";
const IMAGE_REPOSITORY: &str =
    "https://dl.google.com/android/repository/sys-img/google_apis_playstore";

#[derive(Debug, PartialEq, Eq)]
pub struct License {
    pub id: &'static str,
    pub text: &'static str,
}

pub static SDK_LICENSE: License = License {
    id: "android-sdk-license",
    text: include_str!("../../assets/licenses/android-sdk-license.txt"),
};

pub static TRANSLATION_LICENSE: License = License {
    id: "android-sdk-arm-dbt-license",
    text: include_str!("../../assets/licenses/android-sdk-arm-dbt-license.txt"),
};

#[derive(Debug)]
pub struct Package {
    pub name: &'static str,
    pub component: &'static str,
    pub proof: &'static str,
    pub repository: &'static str,
    pub file: &'static str,
    pub sha1: &'static str,
    pub size: u64,
    pub license: &'static License,
}

impl Package {
    pub fn url(&self) -> String {
        format!("{}/{}", self.repository, self.file)
    }

    pub fn installed_in(&self, sdk: &Path) -> bool {
        sdk.join(self.component).join(self.proof).is_file()
    }
}

static MAC: [Package; 3] = [
    Package {
        name: "Android platform tools",
        component: "platform-tools",
        proof: "adb",
        repository: EMULATOR_REPOSITORY,
        file: "platform-tools_r37.0.3-darwin.zip",
        sha1: "d48920e2650321710b4d15d3acd9e277d59cd55b",
        size: 16_597_626,
        license: &SDK_LICENSE,
    },
    Package {
        name: "Android Emulator",
        component: "emulator",
        proof: "emulator",
        repository: EMULATOR_REPOSITORY,
        file: "emulator-darwin_aarch64-16970787.zip",
        sha1: "3ec739595d44092e835f006d806dd380bc8d6dd7",
        size: 420_629_851,
        license: &SDK_LICENSE,
    },
    Package {
        name: "Android 11 with Google Play",
        component: "system-images/android-30/google_apis_playstore/arm64-v8a",
        proof: "system.img",
        repository: IMAGE_REPOSITORY,
        file: "arm64-v8a-30_r10-darwin.zip",
        sha1: "7208c0b72b51adb561595e62891763d7322964a0",
        size: 1_308_440_072,
        license: &TRANSLATION_LICENSE,
    },
];

static LINUX: [Package; 3] = [
    Package {
        name: "Android platform tools",
        component: "platform-tools",
        proof: "adb",
        repository: EMULATOR_REPOSITORY,
        file: "platform-tools_r37.0.3-linux.zip",
        sha1: "e1579b288a7ae4e9bc28dedec6a154d78b3c04ed",
        size: 9_571_024,
        license: &SDK_LICENSE,
    },
    Package {
        name: "Android Emulator",
        component: "emulator",
        proof: "emulator",
        repository: EMULATOR_REPOSITORY,
        file: "emulator-linux_x64-16970787.zip",
        sha1: "5f7314368fc6c05c937f6991bb4106214dc389e7",
        size: 350_068_887,
        license: &SDK_LICENSE,
    },
    Package {
        name: "Android 11 with Google Play",
        component: "system-images/android-30/google_apis_playstore/x86_64",
        proof: "system.img",
        repository: IMAGE_REPOSITORY,
        file: "x86_64-30_r10-linux.zip",
        sha1: "ead1babced6bdfaa8e641faeb6ed115ca603c4a9",
        size: 1_404_405_641,
        license: &TRANSLATION_LICENSE,
    },
];

pub fn packages(mac: bool, abi: &str) -> Option<&'static [Package; 3]> {
    match (mac, abi) {
        (true, "arm64-v8a") => Some(&MAC),
        (false, "x86_64") => Some(&LINUX),
        _ => None,
    }
}
