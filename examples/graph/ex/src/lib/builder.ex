defmodule App.Conn do
  def send_resp(c), do: c
end
defmodule App.Builder do
  import App.Helpers
  defmacro __using__(_) do
    quote do
      import App.Conn
    end
  end
  def built(), do: helper()
end
defmodule App.Router do
  defmacro __using__(_) do
    quote do
      use App.Builder
    end
  end
end
defmodule App.Routes do
  use App.Router
  import App.Builder
  def go(c) do
    send_resp(c)
    built()
  end
end
