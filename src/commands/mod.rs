pub mod archive;
pub mod docker;
pub mod git;
pub mod io;
pub mod package;
pub mod shared;
pub mod text;

pub fn register_all(reg: &mut crate::registry::CommandRegistry) {
    io::register(reg);
    git::register(reg);
    docker::register(reg);
    package::register(reg);
    archive::register(reg);
    text::register(reg);
}
