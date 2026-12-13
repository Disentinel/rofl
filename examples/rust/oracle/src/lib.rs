// The oracle of @rust's standard library: each function's effects are written in ../expected.rofl before the model
// was asked. text: memory only; sys: each reaches the disk, the environment, a process, the clock, the network, a
// stream or a thread.
pub mod sys;
pub mod text;
