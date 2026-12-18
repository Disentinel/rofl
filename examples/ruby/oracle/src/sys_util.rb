# Each reaches the disk, the environment, the host, the clock, the generator, the console, a process or the network.
require "securerandom"
require "open3"
require "socket"
require "etc"
require "net/http"

def read_config(p)
  File.read(p)
end
def read_lines(p)
  File.readlines(p)
end
def save(p, s)
  File.write(p, s)
end
def append(p, s)
  File.open(p, "a") { |f| f.write(s) }
end
def exists(p)
  File.exist?(p)
end
def size_of(p)
  File.size(p)
end
def remove(p)
  File.delete(p)
end
def make_dir(p)
  Dir.mkdir(p)
end
def list(d)
  Dir.children(d)
end
def glob(pat)
  Dir.glob(pat)
end
def cwd
  Dir.pwd
end
def user_home
  Dir.home
end
def home
  ENV["HOME"]
end
def set_flag
  ENV["APP_FLAG"] = "1"
end
def path_env
  ENV.fetch("PATH")
end
def now
  Time.now
end
def tick
  Process.clock_gettime(Process::CLOCK_MONOTONIC)
end
def nap
  sleep(0.1)
end
def roll
  rand(1..6)
end
def shuffled(xs)
  xs.shuffle
end
def token
  SecureRandom.hex(16)
end
def say(s)
  puts(s)
end
def show(x)
  p(x)
end
def out(s)
  print(s)
end
def note(s)
  warn(s)
end
def err(s)
  $stderr.puts(s)
end
def ask
  $stdin.gets
end
def quit
  exit(1)
end
def run(cmd)
  system(cmd)
end
def start(cmd)
  Process.spawn(cmd)
end
def capture(cmd)
  Open3.capture2(cmd)
end
def pid
  Process.pid
end
def host_name
  Socket.gethostname
end
def cores
  Etc.nprocessors
end
def resolve(h)
  Addrinfo.getaddrinfo(h, nil)
end
def dial(h)
  TCPSocket.new(h, 80)
end
def fetch(u)
  Net::HTTP.get(URI(u))
end
