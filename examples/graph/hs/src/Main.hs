module Main where
import App.Util
import qualified App.Util as U

run :: Bool
run = check "x" && U.check (show U.make)

main :: IO ()
main = print (start 1)
  where start n = n + 1
