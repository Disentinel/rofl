require 'socket'
require 'net/http'
require 'open3'
require 'fileutils'
require 'securerandom'
require 'json'

def fetch(uri)
  Net::HTTP.get(URI(uri))
end

def post(host, port, body)
  http = Net::HTTP.new(host, port)
  http.use_ssl = true
  http.request(Net::HTTP::Get.new("/"))
end

def start(host)
  Net::HTTP.start(host, 80) { |h| h.get("/") }
end

def save(path, data)
  File.write(path, data)
end

def load_file(path)
  File.read(path)
end

def append(path, data)
  f = File.open(path, "a")
  f.write(data)
  f.close
end

def clean(path)
  File.delete(path)
  FileUtils.rm_rf(path)
  File.exist?(path)
end

def tree(dir)
  Dir.mkdir(dir)
  Dir.glob("#{dir}/*")
end

def sock(host)
  s = TCPSocket.new(host, 80)
  s.puts "hi"
  s.gets
end

def serve(port)
  server = TCPServer.new(port)
  server.accept
end

def run(cmd)
  system(cmd)
  out, st = Open3.capture2(cmd)
  `ls`
end

def env
  ENV.fetch("HOME")
end

def clock
  sleep 1
  Time.now
end

def dice
  rand(6) + SecureRandom.hex(4)
end

def talk
  puts "hi"
  $stdin.gets
  $stderr.puts "x"
  gets
end

def quit
  Process.kill("TERM", Process.pid)
  exit 1
end

def pure(a, b)
  JSON.generate([a, b]).upcase
end

class Client
  def initialize(host)
    @sock = TCPSocket.new(host, 80)
  end

  def ping
    @sock.puts "ping"
  end

  def local(path)
    File.open(path, "w") { |f| f.write("x") }
  end

  def pure_part(a)
    a.to_s.strip
  end
end

def shout
  STDOUT.puts "x"
end

def env_home
  ENV["HOME"]
end

def env_set(v)
  ENV["HOME"] = v
end

def complain(m)
  $stderr.puts m
  warn m
end

def read_only(p)
  File.open(p, "r") { |f| f.gets }
end

def spin
  Thread.new { 1 }
end
