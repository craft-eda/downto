-- The subprogram associated with a generic of a package instance reads the
-- constants of the block elaborated before the instance (LRM 6.5.6.2, 14.3.3,
-- 14.4.2.9): with m = 5, d = 4 * 5 = 20. So it is in a block, a generate
-- statement, where m = 5 + 10 * j, and a process.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : natural = 4
-- CHECK-NEXT:   constant m : natural = 5
-- CHECK-NEXT:   constant c : natural = 20
-- CHECK-NEXT:   constant e : natural = 11
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant bm : natural = 6
-- CHECK-NEXT:     constant c : natural = 29
-- CHECK-NEXT:   ge(1): for generate
-- CHECK-NEXT:     constant j : integer = 1
-- CHECK-NEXT:     constant m : natural = 15
-- CHECK-NEXT:     constant c : natural = 60
-- CHECK-NEXT:   ge(2): for generate
-- CHECK-NEXT:     constant j : integer = 2
-- CHECK-NEXT:     constant m : natural = 25
-- CHECK-NEXT:     constant c : natural = 100
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant m : natural = 7
-- CHECK-NEXT:     constant c : natural = 28
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural; function fn(x : natural) return natural);
  constant d : natural := fn(w);
  function f(x : natural) return natural;
end package;
package body g is
  function f(x : natural) return natural is
  begin
    return fn(x) + 1;
  end function;
end package body;
entity top is
  generic (w : natural := 4);
end entity;
architecture a of top is
  constant m : natural := w + 1;
  function loc(x : natural) return natural is
  begin
    return x * m;
  end function;
  package q is new work.g generic map (w => w, fn => loc);
  constant c : natural := q.d;
  constant e : natural := q.f(2);
begin
  b : block is
    constant bm : natural := w + 2;
    function loc(x : natural) return natural is
    begin
      return x * bm + m;
    end function;
    package q is new work.g generic map (w => w, fn => loc);
    constant c : natural := q.d;
  begin
  end block;
  ge : for j in 1 to 2 generate
    constant m : natural := w + 1 + 10 * j;
    function loc(x : natural) return natural is
    begin
      return x * m;
    end function;
    package q is new work.g generic map (w => w, fn => loc);
    constant c : natural := q.d;
  begin
  end generate;
  p : process is
    constant m : natural := w + 3;
    pure function loc(x : natural) return natural is
    begin
      return x * m;
    end function;
    package q is new work.g generic map (w => w, fn => loc);
    constant c : natural := q.d;
  begin
    wait;
  end process;
end architecture;
