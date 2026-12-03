module Greeting
  def greet(name)
    name
  end

  def shout(name)
    greet(name)
  end
end

class Greeter
  include Greeting

  def welcome
    greet("all")
  end
end

class Other
  def greet(name)
    name
  end

  def pair
    status, body = [1, 2]
    body
  end
end

describe "mixing in a block" do
  include Greeting
  it "is no mixin of the class around" do
    greet("x")
  end
end
