# Text, numbers, collections, encodings and dates given: each works in memory only.
require "shellwords"
require "uri"

def slugify(s)
  s.downcase.strip.gsub(/[^a-z0-9]+/, "-")
end
def word_counts(t)
  t.split.tally
end
def average(xs)
  xs.sum.to_f / xs.size
end
def parse_port(s)
  Integer(s, 10)
end
def pad_left(s, n)
  s.rjust(n, "0")
end
def sorted_keys(h)
  h.keys.sort
end
def join_upper(xs)
  xs.map(&:upcase).join(",")
end
def hex(n)
  n.to_s(16)
end
def fib(n)
  n < 2 ? n : fib(n - 1) + fib(n - 2)
end
def clamp(x)
  x.clamp(0, 100)
end
def lines(t)
  t.lines.map(&:chomp)
end
def emails(t)
  t.scan(/\S+@\S+/)
end
def squeezed(s)
  s.squeeze(" ")
end
def replaced(s)
  s.sub("a", "b").tr("x", "y")
end
def encode64(s)
  [s].pack("m0")
end
def decode64(s)
  s.unpack1("m0")
end
def money(cents)
  format("%.2f", cents / 100.0)
end
def uniq(xs)
  xs.uniq.compact
end
def evens(xs)
  xs.select(&:even?)
end
def reversed(s)
  s.reverse.center(20)
end
def total(n)
  (1..n).reduce(0) { |a, b| a + b }
end
def third(r)
  Rational(1, 3) + r
end
def words(s)
  Shellwords.split(s)
end
def host(u)
  URI.parse(u).host
end
def ratio(a, b)
  (a.to_f / b).round(2)
end
def grouped(xs)
  xs.group_by(&:size).transform_values(&:count)
end
def frozen(h)
  h.merge(a: 1).freeze
end
def digits(n)
  n.digits.each_slice(3).map(&:sum)
end
