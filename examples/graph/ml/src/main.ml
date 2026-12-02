open Util
let start n = n + 1
let run () =
  let _ = start 1 in
  let _ = Util.check "x" in
  let _ = make () in
  Inner.helper 2
let () = ignore (run ())
