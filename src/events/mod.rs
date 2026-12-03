use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

#[derive(Event)]
#[event(broadcast(public = "rustlab", immediately))]
pub struct LabPing {
    pub message: String,
}
