let check s = s <> ""
let make () = check "y"
module Inner = struct
  let helper x = x + 1
end
type t = Wrap of int
