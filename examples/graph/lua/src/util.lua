local M = {}
function M.check(s) return true end
function M.make() return M.check("x") end
return M
