require_relative "base"
require_relative "util/checker"

class Server < Base
  def run
    start(1)
    @checker = Util::Checker.new
    @checker.check("x")
    Util::Checker.make
    helper
  end

  def start(n)
    log(n)
  end
end
