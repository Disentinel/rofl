local util = require("util")
local function helper() return 1 end
function run()
  util.check("x")
  util.make()
  helper()
end
run()
local make = require("maker")
make()
require("maker")()
