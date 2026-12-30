//! The things in the pictures of the lessons: our own drawings, all of one hand, 120 by 90.

/// All of them by name.
pub const ALL: &[(&str, &[u8])] = &[
    ("address", include_bytes!("../art/address.svg")),
    ("bin", include_bytes!("../art/bin.svg")),
    ("book", include_bytes!("../art/book.svg")),
    ("browser", include_bytes!("../art/browser.svg")),
    ("car", include_bytes!("../art/car.svg")),
    ("car-2", include_bytes!("../art/car-2.svg")),
    ("car-3", include_bytes!("../art/car-3.svg")),
    ("chip", include_bytes!("../art/chip.svg")),
    ("clipboard", include_bytes!("../art/clipboard.svg")),
    ("clock", include_bytes!("../art/clock.svg")),
    ("computer", include_bytes!("../art/computer.svg")),
    ("container", include_bytes!("../art/container.svg")),
    ("container-2", include_bytes!("../art/container-2.svg")),
    ("container-new", include_bytes!("../art/container-new.svg")),
    ("container-off", include_bytes!("../art/container-off.svg")),
    ("copy", include_bytes!("../art/copy.svg")),
    ("database", include_bytes!("../art/database.svg")),
    ("disk", include_bytes!("../art/disk.svg")),
    ("door", include_bytes!("../art/door.svg")),
    ("globe", include_bytes!("../art/globe.svg")),
    ("heart", include_bytes!("../art/heart.svg")),
    ("nap", include_bytes!("../art/nap.svg")),
    ("order", include_bytes!("../art/order.svg")),
    ("parcel", include_bytes!("../art/parcel.svg")),
    ("person", include_bytes!("../art/person.svg")),
    ("pipe", include_bytes!("../art/pipe.svg")),
    ("pod", include_bytes!("../art/pod.svg")),
    ("pod-lost", include_bytes!("../art/pod-lost.svg")),
    ("pod-new", include_bytes!("../art/pod-new.svg")),
    ("program", include_bytes!("../art/program.svg")),
    ("recipe", include_bytes!("../art/recipe.svg")),
    ("seat", include_bytes!("../art/seat.svg")),
    ("seat-2", include_bytes!("../art/seat-2.svg")),
    ("server", include_bytes!("../art/server.svg")),
    ("shop", include_bytes!("../art/shop.svg")),
    ("signpost", include_bytes!("../art/signpost.svg")),
    ("site", include_bytes!("../art/site.svg")),
    ("value", include_bytes!("../art/value.svg")),
    ("warehouse", include_bytes!("../art/warehouse.svg")),
    ("worker", include_bytes!("../art/worker.svg")),
    ("workshop", include_bytes!("../art/workshop.svg")),
];

/// The file of one drawing.
#[must_use]
pub fn file(name: &str) -> Option<&'static [u8]> {
    let at = ALL.binary_search_by(|(n, _)| (*n).cmp(name)).ok()?;
    Some(ALL[at].1)
}
