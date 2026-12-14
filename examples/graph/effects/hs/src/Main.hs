module Main where

import System.IO
import System.Environment (getArgs, lookupEnv)
import qualified Data.ByteString as B
import qualified Data.Text.IO as TIO
import qualified System.Directory as D
import Data.Time.Clock (getCurrentTime)
import Control.Concurrent
import System.Exit
import System.Process
import System.Random (randomRIO)
import Network.HTTP.Simple
import Network.Socket

-- an opened module, bare names
greet :: IO ()
greet = do
  putStrLn "hi"
  s <- getLine
  writeFile "out.txt" s
  hFlush stdout

-- names listed in the import
args :: IO [String]
args = getArgs

-- qualified by alias
slurp :: FilePath -> IO ()
slurp p = do
  b <- B.readFile p
  TIO.putStrLn "x"
  ok <- D.doesFileExist p
  D.removeFile p

-- qualified in full
now :: IO ()
now = do
  t <- Data.Time.Clock.getCurrentTime
  System.Exit.exitFailure

-- free names from opened modules
nap :: IO ()
nap = threadDelay 100 >> callCommand "ls" >> randomRIO (1, 6 :: Int) >>= print

web :: IO ()
web = do
  r <- httpLBS "http://x"
  return ()

sock :: IO ()
sock = do
  s <- socket AF_INET Stream 0
  connect s undefined

pure1 :: Int -> Int
pure1 x = x + 1

-- qualified in full, applied
full :: IO ()
full = do
  Prelude.putStrLn "x"
  System.Exit.exitWith (ExitFailure 2)
  System.IO.hPutStrLn stderr "e"
  System.Environment.setEnv "A" "b"
  System.Process.callProcess "ls" []

-- a function of the corpus that calls others
chain :: IO ()
chain = greet >> slurp "p"

-- actions with no argument, run as statements
bare :: IO ()
bare = do
  t <- getCurrentTime
  a <- getArgs
  hFlush stdout
  exitFailure

-- a write to a handle goes where the handle says
warn :: Handle -> IO ()
warn h = do
  hPutStrLn stderr "warn"
  hPutStr stdout "out"
  hPutStrLn h "log"
