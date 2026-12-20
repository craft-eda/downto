package p is
  type W is range 0 to 255;
  function read_word(i : integer) return W;
  function read_word(i : integer) return integer;
  function widen(v : W) return integer;
  constant n : integer := widen(read_word(1) + 2 * 3);
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 201..228 Call : integer
