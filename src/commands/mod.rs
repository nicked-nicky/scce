pub mod io;

pub fn register_all(reg: &mut crate::registry::CommandRegistry) {
    io::register(reg);
}
