-- A package instance declared in a block is elaborated there with the
-- values of its actuals (LRM 14.4.2.9), its body included: k = 14, m = 15,
-- f = 14 + 15 + 5 = 34, and nest.b = (4 + 1) * 100. The default z = w + 1 of
-- an unassociated generic is an implicit actual (14.3.3.1), and a generic
-- type denotes the subtype of its actual (14.3.3.3).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : positive = 4
-- CHECK-NEXT:   constant kp : natural = 14
-- CHECK-NEXT:   constant fp : natural = 34
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 14)
-- CHECK-NEXT:   signal s2 : bit_vector(4 downto 0)
-- CHECK-NEXT:   signal s3 : bit_vector(0 to 4)
-- CHECK-NEXT:   signal s4 : e_t
-- CHECK-NEXT:   signal s5 : bit_vector(0 to 500)
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     signal s6 : bit_vector(0 to 16)
-- CHECK-NEXT:     signal s7 : bit_vector(0 to 40)
-- CHECK-NEXT:     pr: process
-- CHECK-NEXT:       variable v : bit_vector(0 to 16)
-- CHECK-NEXT:       variable x : bit_vector(0 to 17)
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     signal s6 : bit_vector(0 to 17)
-- CHECK-NEXT:     signal s7 : bit_vector(0 to 43)
-- CHECK-NEXT:     pr: process
-- CHECK-NEXT:       variable v : bit_vector(0 to 17)
-- CHECK-NEXT:       variable x : bit_vector(0 to 18)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural; type t; z : natural := w + 1);
  constant k : natural;
  constant l : natural := w + 1;
  subtype z_t is bit_vector(z - 1 downto 0);
  type arr is array (0 to w) of t;
  function f return natural;
  package nest is
    constant a : natural := w + 1;
    constant b : natural;
  end package;
end package;
package body g is
  constant k : natural := w + 10;
  constant m : natural := k + 1;
  function f return natural is
  begin
    return k + m + l;
  end function;
  package body nest is
    constant b : natural := a * 100;
  end package body;
end package body;
entity top is
  generic (w : positive := 4);
end entity;
architecture a of top is
  subtype e_t is bit_vector(w * 2 downto 1);
  package p is new work.g generic map (w => w, t => e_t);
  constant kp : natural := p.k;
  constant fp : natural := p.f;
  signal s1 : bit_vector(0 to p.k);
  signal s2 : bit_vector(p.z_t'range);
  signal s3 : bit_vector(p.arr'range);
  signal s4 : p.t;
  signal s5 : bit_vector(0 to p.nest.b);
begin
  g : for i in 1 to 2 generate
    package q is new work.g generic map (w => p.l + i, t => bit);
    signal s6 : bit_vector(0 to q.k);
    signal s7 : bit_vector(0 to q.f);
  begin
    pr : process is
      package r is new work.g generic map (w => q.l, t => bit);
      variable v : bit_vector(0 to q.k);
      variable x : bit_vector(0 to r.k);
    begin
      wait;
    end process;
  end generate;
end architecture;
