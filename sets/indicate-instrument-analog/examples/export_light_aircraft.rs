//! Export the general aviation plates for an offline renderer.
//!
//! Supply the destination directory as the first argument.
//! The index gives the byte range of each standard Indicate scene.

use indicate_instrument_analog::general_aviation::{INSTRUMENTS, SIDE};
use indicate_instrument_scene::{MAX_SCENE_BYTES, SceneWriter, validate_layers};
use std::io::{self, Error, ErrorKind};
use std::path::PathBuf;

fn main() -> io::Result<()> {
    let directory = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "supply an output directory"))?;
    let mut scenes = Vec::new();
    let mut records = Vec::new();
    let mut buffer = vec![0; MAX_SCENE_BYTES];
    for instrument in INSTRUMENTS {
        let mut plates = Vec::new();
        for plate in instrument.plates {
            let mut writer =
                SceneWriter::new(&mut buffer).map_err(|e| Error::other(format!("{e:?}")))?;
            plate
                .write(&mut writer)
                .map_err(|e| Error::other(format!("{e:?}")))?;
            let used = writer.finish();
            let bytes = buffer
                .get(..used)
                .ok_or_else(|| Error::other("scene size"))?;
            validate_layers(bytes).map_err(|e| Error::other(format!("{e:?}")))?;
            let offset = scenes.len();
            scenes.extend_from_slice(bytes);
            plates.push(format!(
                r#"    {{"surface":"{:?}","drive":"{:?}","height_mm":{},"radius":{},"lit":{},"start":{},"end":{}}}"#,
                plate.surface, plate.drive, plate.height_mm, plate.radius, plate.lit, offset, scenes.len()));
        }
        records.push(format!(
            "  \"{}\": [\n{}\n  ]",
            instrument.id,
            plates.join(",\n")
        ));
    }
    let index = format!(
        "{{\"side\":{SIDE},\"profiles\":{{\n{}\n}}}}\n",
        records.join(",\n")
    );
    std::fs::create_dir_all(&directory)?;
    std::fs::write(directory.join("plates.scenes"), scenes)?;
    std::fs::write(directory.join("plates.json"), index)
}
