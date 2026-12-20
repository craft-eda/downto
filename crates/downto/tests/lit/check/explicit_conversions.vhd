package p is
  type Word is range 0 to 255;
  constant n : integer := 10;
  constant wv : Word := Word(n);
  constant m : integer := integer(wv) mod 8;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 70..72 Literal : integer
-- CHECK-NEXT: 98..105 Conversion : Word@20
-- CHECK-NEXT: 133..150 Arithmetic : integer
