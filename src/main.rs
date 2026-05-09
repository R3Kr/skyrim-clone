mod app;
mod audio;
mod combat;
mod dev;
mod interaction;
mod inventory;
mod npc;
mod player;
mod quest;
mod ui;
mod world;

use app::SkyrimClonePlugin;
use bevy::prelude::*;

fn main() {
    App::new().add_plugins(SkyrimClonePlugin).run();
}
