-- A package instance declared in a subprogram whose actuals name the generics
-- of the entity, or what is computed from them, has its values, which no call
-- changes (LRM 14.6): c = 3 * 2 + 1 = 7. So it is through constants of the
-- subprogram and instances of it: q.k = 5 * 2, r.k = 10 * 2 and d = 21. In a
-- process v = 9 gives 9 * 2 + 1 = 19, and in a generate statement the bound of
-- s is (i + 3) * 2 + 1.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant m : natural = 4
-- CHECK-NEXT:   constant c : natural = 7
-- CHECK-NEXT:   constant d : natural = 21
-- CHECK-NEXT:   ge(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     signal s : bit_vector(1 to 9)
-- CHECK-NEXT:   ge(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     signal s : bit_vector(1 to 11)
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant v : natural = 9
-- CHECK-NEXT:     constant r : natural = 19
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : positive);
  constant k : natural := w * 2;
  constant b : natural;
end package;
package body g is
  constant b : natural := k + 1;
end package body;
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  constant m : natural := n + 1;
  function f(x : natural) return natural is
    package q is new work.g generic map (w => n);
  begin
    return q.k + x;
  end function;
  function f2(x : natural) return natural is
    constant o : natural := m + 1;
    package q is new work.g generic map (w => o);
    package r is new work.g generic map (w => q.k);
  begin
    return r.k + x;
  end function;
  constant c : natural := f(1);
  constant d : natural := f2(1);
begin
  p : process
    constant v : natural := n * 3;
    function pf return natural is
      package q is new work.g generic map (w => v);
    begin
      return q.b;
    end function;
    constant r : natural := pf;
  begin
    wait;
  end process;
  ge : for i in 1 to 2 generate
    function gf return natural is
      package q is new work.g generic map (w => i + n);
    begin
      return q.b;
    end function;
    signal s : bit_vector(1 to gf);
  begin
  end generate;
end architecture;
