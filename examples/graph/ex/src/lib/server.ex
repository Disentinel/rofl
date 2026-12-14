defmodule App.Server do
  alias App.Util.Checker
  import App.Helpers

  def run() do
    start(1)
    Checker.check("x")
    App.Util.Checker.make()
    helper()
  end

  defp start(n), do: log(n)
  defp log(_m), do: :ok
end
