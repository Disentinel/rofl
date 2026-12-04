local socket = require("socket")
local http = require("socket.http")
local ltn12 = require("ltn12")
local lfs = require("lfs")
local posix = require("posix")
local unistd = require("posix.unistd")
local cjson = require("cjson")
local fsx = require("fsx")

local M = {}

function M.fetch(url)
  return http.request(url)
end

function M.dial(host, port)
  local conn = socket.tcp()
  conn:connect(host, port)
  conn:send("ping\n")
  local reply = conn:receive("*l")
  conn:close()
  return reply
end

function M.serve(port)
  local server = assert(socket.bind("*", port))
  local client = server:accept()
  client:send("hello\n")
  return client
end

function M.resolve(name)
  return socket.dns.toip(name)
end

function M.wait(seconds)
  socket.sleep(seconds)
end

function M.now()
  return socket.gettime()
end

function M.save(path, data)
  local f = assert(io.open(path, "w"))
  f:write(data)
  f:close()
end

function M.load(path)
  local f = io.open(path, "r")
  local data = f:read("*a")
  f:close()
  return data
end

function M.each_line(path)
  for line in io.lines(path) do
    print(line)
  end
end

function M.run(cmd)
  local p = io.popen(cmd)
  local out = p:read("*a")
  p:close()
  return out
end

function M.shell(cmd)
  return os.execute(cmd)
end

function M.env(name)
  return os.getenv(name)
end

function M.clean(path)
  os.remove(path)
  os.rename(path, path .. ".old")
  return os.tmpname()
end

function M.stamp()
  return os.time(), os.clock(), os.date("%Y")
end

function M.roll()
  math.randomseed(os.time())
  return math.random(1, 6)
end

function M.stop()
  os.exit(1)
end

function M.stat(path)
  local attr = lfs.attributes(path)
  lfs.mkdir(path .. ".d")
  lfs.chdir(path)
  lfs.rmdir(path .. ".d")
  for name in lfs.dir(path) do
    print(name)
  end
  return attr, lfs.currentdir()
end

function M.fork_it()
  local pid = posix.fork()
  posix.sleep(1)
  unistd.getpid()
  posix.kill(pid, 15)
  return posix.getenv("HOME")
end

function M.ask()
  io.write("name: ")
  io.stdout:write("x")
  io.stderr:write("e")
  return io.read("*l")
end

function M.show(v)
  print(cjson.encode(v))
end

function M.pure(a, b)
  return string.format("%s%s", a, b) .. table.concat({ a, b })
end

function M.wipe(p)
  return fsx.remove(p)
end

local lfs_ok, plfs
local function init()
  lfs_ok, plfs = pcall(require, "lfs")
end

function M.size(p)
  init()
  return plfs.attributes(p, "size")
end

return M
