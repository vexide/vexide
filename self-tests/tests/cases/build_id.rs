//! Build ID tests.
//!
//! The `thumbv7a-vex-v5` linker script should include the GNU Build ID in the binary so programs
//! can identify which program build is running.

use std::{mem::size_of, slice};

use libtest_mimic::Failed;
use vexide::peripherals::Peripherals;

unsafe extern "C" {
    static __build_id_start: BuildIdNote;
    static __build_id_end: u8;
}

/// Note type of a GNU build ID.
const NT_GNU_BUILD_ID: u32 = 3;
/// Name of a GNU build ID note.
const NOTE_NAME: [u8; 4] = *b"GNU\0";

/// The start of a GNU build ID note.
#[repr(C)]
struct BuildIdNote {
    name_len: u32,
    id_len: u32,
    kind: u32,
    name: [u8; 4],
}

/// Tests that the program image contains a GNU build ID note with a non-empty ID.
pub async fn test_build_id_present(_peripherals: Peripherals) -> Result<(), Failed> {
    let start = (&raw const __build_id_start).cast::<u8>();
    let len = (&raw const __build_id_end) as usize - start as usize;
    if len < size_of::<BuildIdNote>() {
        return Err(format!("build ID section is not large enough ({len} bytes)").into());
    }

    // SAFETY: The linker script places this symbol on the Build ID.
    let note = unsafe { &__build_id_start };

    if note.kind != NT_GNU_BUILD_ID {
        return Err(format!("note type is {}, expected {NT_GNU_BUILD_ID}", note.kind).into());
    }
    if note.name_len as usize != NOTE_NAME.len() || note.name != NOTE_NAME {
        return Err(format!(
            "note name is {:?} ({} bytes), expected {NOTE_NAME:?}",
            note.name, note.name_len
        )
        .into());
    }

    let id_len = note.id_len as usize;
    if size_of::<BuildIdNote>() + id_len > len {
        return Err(format!("{id_len}-byte build ID doesn't fit in the {len}-byte section").into());
    }

    // SAFETY: The ID follows the note header and was checked to fit in the section.
    let id = unsafe { slice::from_raw_parts(start.add(size_of::<BuildIdNote>()), id_len) };
    if id.is_empty() || id.iter().all(|&b| b == 0) {
        return Err(format!("build ID is empty: {id:02x?}").into());
    }

    Ok(())
}
