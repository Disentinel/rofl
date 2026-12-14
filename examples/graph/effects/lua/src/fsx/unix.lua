local unix = {}
function unix.remove(p) return os.remove(p) end
return unix
