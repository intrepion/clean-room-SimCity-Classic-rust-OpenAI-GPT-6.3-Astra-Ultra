use ebbstreet_graphics::window;
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let ticks = match &args[..] {
        [] => ebbstreet_engine::DEADLINE,
        [flag, n] if flag == "--replay" => window::ticks(n)?,
        _ => return Err("Usage: ebbstreet-no-ui [--replay ticks]".into()),
    };
    window::replay(ticks, |_, _| {})
}
