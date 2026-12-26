#[path = "../resource.rs"]
mod resource;

fn main() {
    resource::embed(&resource::Program {
        file: "cleanest.exe",
        description: "Cleanest",
        level: "asInvoker",
    });
}
