//! 存檔（第 20、21 天）：每 5 秒、還有結束的時候，把改過的區塊存起來。

use std::path::PathBuf;

use bevy::prelude::*;
use day29::save::save_chunk;
use day29::stream::Map;

use crate::dig::Edits;

#[derive(Resource)]
struct SaveDir(PathBuf);

/// 每 5 秒、還有結束的時候，把改過的區塊存起來
fn autosave(
    time: Res<Time>,
    mut t: Local<f32>,
    map: Res<Map>,
    mut edits: ResMut<Edits>,
    dir: Res<SaveDir>,
    exit: MessageReader<AppExit>,
) {
    *t += time.delta_secs();
    if *t < 5.0 && exit.is_empty() {
        return;
    }
    *t = 0.0;
    for cp in std::mem::take(&mut edits.dirty) {
        if let Some(c) = map.0.chunks.get(&cp)
            && let Err(e) = save_chunk(&dir.0, cp, c)
        {
            eprintln!("存不了區塊 {cp:?}：{e}");
        }
    }
}

/// 存檔：`dir` 是存檔的資料夾
pub struct SavePlugin {
    pub dir: PathBuf,
}

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        let _ = std::fs::create_dir_all(&self.dir);
        app.insert_resource(SaveDir(self.dir.clone()))
            .add_systems(Last, autosave);
    }
}
