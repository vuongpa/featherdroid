mod avd;
pub mod engine;
mod process;
pub mod provision;
pub mod sdk;

const MIRROR_INSTALL: &str = "brew install scrcpy";

const SDKMANAGER_INSTALL: &str =
    "brew install --cask android-commandlinetools && brew install openjdk@21, then set JAVA_HOME";
