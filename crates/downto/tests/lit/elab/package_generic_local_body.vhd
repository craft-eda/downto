-- An instance of a generic package that is itself declared in a declarative
-- part has a body, elaborated right after the declaration of the instance
-- (LRM 4.8, 4.9, 14.4.2.9): with w = 4, k = 8, h = 8 + 9 = 17 and n = 9 * 3 =
-- 27. A function declared only in the body gives m = 8 + 3 = 11. It reads the block, whose generic is v = 3, and is elaborated for each
-- block of a generate statement and with a process.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic v : natural = 3
-- CHECK-NEXT:   constant c1 : natural = 8
-- CHECK-NEXT:   constant c2 : natural = 17
-- CHECK-NEXT:   constant c3 : natural = 27
-- CHECK-NEXT:   constant c4 : natural = 11
-- CHECK-NEXT:   constant d1 : natural = 6
-- CHECK-NEXT:   constant d2 : natural = 13
-- CHECK-NEXT:   constant d3 : natural = 21
-- CHECK-NEXT:   ge(1): for generate
-- CHECK-NEXT:     constant j : integer = 1
-- CHECK-NEXT:     constant c1 : natural = 31
-- CHECK-NEXT:     constant c2 : natural = 62
-- CHECK-NEXT:   ge(2): for generate
-- CHECK-NEXT:     constant j : integer = 2
-- CHECK-NEXT:     constant c1 : natural = 32
-- CHECK-NEXT:     constant c2 : natural = 64
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant c1 : natural = 300
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (v : natural := 3);
end entity;
architecture a of top is
  package g is
    generic (w : natural);
    constant k : natural;
    constant m : natural;
    function h return natural;
    package nest is
      constant n : natural;
    end package;
  end package;
  package body g is
    constant k : natural := w * 2;
    constant i : natural := k + 1;
    function plus(x : natural) return natural is
    begin
      return x + v;
    end function;
    constant m : natural := plus(k);
    function h return natural is
    begin
      return k + i;
    end function;
    package body nest is
      constant n : natural := i * v;
    end package body;
  end package body;
  package q is new g generic map (w => 4);
  package r is new g generic map (w => v);
  constant c1 : natural := q.k;
  constant c2 : natural := q.h;
  constant c3 : natural := q.nest.n;
  constant c4 : natural := q.m;
  constant d1 : natural := r.k;
  constant d2 : natural := r.h;
  constant d3 : natural := r.nest.n;
begin
  ge : for j in 1 to 2 generate
    package l is
      generic (w : natural);
      constant k : natural;
    end package;
    package body l is
      constant k : natural := w * 10 + j;
    end package body;
    package q is new l generic map (w => v);
    package r is new g generic map (w => q.k);
    constant c1 : natural := q.k;
    constant c2 : natural := r.k;
  begin
  end generate;
  p : process is
    package l is
      generic (w : natural);
      constant k : natural;
    end package;
    package body l is
      constant k : natural := w * 100;
    end package body;
    package q is new l generic map (w => v);
    constant c1 : natural := q.k;
  begin
    wait;
  end process;
end architecture;
