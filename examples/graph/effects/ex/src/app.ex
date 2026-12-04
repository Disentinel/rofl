defmodule App do
  def disk(p) do
    File.read!(p)
    File.write(p, "x")
    File.rm(p)
    File.stat(p)
    File.ls("/tmp")
  end

  def erl do
    {:ok, s} = :gen_tcp.connect('localhost', 80, [])
    :gen_tcp.send(s, "hi")
    :inet.gethostbyname('x')
    :os.getenv('HOME')
    :timer.sleep(10)
    :rand.uniform(5)
  end

  def sys do
    System.get_env("HOME")
    System.put_env("A", "b")
    System.cmd("ls", [])
    System.halt(0)
    System.os_time()
    Process.sleep(10)
    IO.puts("x")
    IO.gets("")
    Enum.random([1, 2])
    DateTime.utc_now()
    Port.open({:spawn, "ls"}, [])
    HTTPoison.get("http://x")
    Req.get!("http://x")
    Plug.Cowboy.http(App, [])
    Path.join("a", "b")
  end
  def say(dev) do
    IO.puts("hi")
    IO.puts(:stderr, "oops")
    IO.write(dev, "to a file the model cannot name")
    "x" |> IO.inspect(label: "piped")
    IO.warn("w")
  end
end
