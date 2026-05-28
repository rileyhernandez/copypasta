// Copyright (C) 2026 Riley Hernandez
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use relm4::RelmApp;
use std::env;
use std::path::PathBuf;

mod app;
mod components;
mod config;

use app::App;
use config::Config;

fn main() {
    let home = env::var("HOME").expect("HOME environment variable not set");
    let mut config_path = PathBuf::from(home);
    config_path.push(".config/copypasta/config.toml");

    let contents = std::fs::read_to_string(&config_path).expect("Failed to read config.toml");

    let config: Config = toml::from_str::<Config>(&contents)
        .expect("Failed to parse TOML configuration")
        .with_path(config_path);

    let app = RelmApp::new("io.github.rileyhernandez.copypasta");
    app.run::<App>(config);
}
