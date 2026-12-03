module App.Util (check, make) where
check :: String -> Bool
check _ = True
make :: Int
make = helper 1
helper :: Int -> Int
helper x = x
