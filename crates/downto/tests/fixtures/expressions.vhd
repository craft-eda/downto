package expressions is
  type Word is range 0 to 255;
  function read_word(i : integer) return Word;
  function read_word(i : integer) return integer;
  function widen(w : Word) return integer;
  constant n : integer := widen(read_word(1) + 2 * 3);
  constant w : Word := Word(n);
  constant m : integer := integer(w) mod 8;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: Call : integer
-- CHECK-NEXT: Conversion : Word
-- CHECK-NEXT: Arithmetic : integer
