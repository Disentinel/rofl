# What a body does, by words

- `seek[search](Q)`: a question, a fact you write in a file of your own: `seek[search]("hash string").`
- `does[search](Q, Rank, F)`: the ten functions whose words best match Q, Rank 1 the best, each said with its text.
- `word_in[search](Q, Word, F, From)`: which word of Q function F holds, and as what (`name`, `local`, `use`, `type`,
  `text`, `op`).

A function's words are its name, the names it binds, reads and reaches as members, its types, its strings and its
operators, cut at a change of case and at any sign (`hashFontFamily` is hash, font, family). Case and an ending do not
matter (`hashed` meets `hash`); `"<< charCodeAt"` asks for a shift too. A rare word weighs more, a word of the name
three times, of a binding twice. No embedding: a word not written in the code is not found, comments are not words yet.

    $ echo 'seek[search]("hash string").' > q.rofl
    $ rofl ask 'does[search](Q, Rank, F)' @js code.rofl q.rofl

On excalidraw: hashString 1, hashFontFamily 2, hashToInteger 4; `"color hex"` colorToHex 1, rgbToHex 4; `"save file"`
fileSave 1. Several questions in one file are answered in one run; a new question is taken by delta in about 0.1 s.
A tie too wide at the tenth place is left out: ask with more words.
