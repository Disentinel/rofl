struct Level { static func tuned(_ n: Int) -> Level { return Level() } }
enum Gait { case trot(Int) }
enum Mode { case fast(Int), slow(Int) }
func slow(_ n: Int) {}
func apply(_ l: Level) {}
func ready(_ n: Int) -> Bool { return true }
func use() {
    apply(.tuned(1))
    let r: Result<Int, Error> = .success(1)
    let m: Mode = .fast(2)
    let s: Mode = .slow(3)
    let g: Gait = .trot(5)
    if !ready(1) { return }
}
