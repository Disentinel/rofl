open Util
let start n = n + 1
let run () =
  let _ = start 1 in
  let _ = Util.check "x" in
  let _ = make () in
  Inner.helper 2
let () = ignore (run ())
type shape = Circle of int | Square of int
let make_circle r = Circle r
let make_tag l = `Assoc l
let make_path r = Util.Wrap r
