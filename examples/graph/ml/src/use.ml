module U = Util
module Q = struct
  let local x = x
end
let a = U.check "a"
let b = Util.(check "b")
let c = Q.local 1
let d = String.length "x"
let e = List.map (fun x -> x) [ 1 ]
let f g = g 2
