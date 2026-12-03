enum Event {
    Click { x: i32, y: i32 },
    Key(char),
    Resize(u32, u32),
    Scroll(i32),
}

fn describe(e: &Event) -> String {
    match e {
        Event::Click { x, y } => format!("click at {x},{y}"),
        Event::Key(c) => format!("key {c}"),
        Event::Resize(w, h) => format!("resize {w}x{h}"),
    }
}

fn main() {
    let events = [Event::Click { x: 3, y: 4 }, Event::Key('q'), Event::Resize(80, 24), Event::Scroll(-1)];
    for e in &events {
        println!("{}", describe(e));
    }
}
