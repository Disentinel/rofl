local fsx = {}
for _, name in ipairs({ "fsx.unix", "fsx.win" }) do
  for k, fn in pairs(require(name)) do fsx[k] = fn end
end
return fsx
