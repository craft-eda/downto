-- Generic packages declared three deep, each reading generics, constants,
-- subprograms and body constants of those around it, instantiated in the
-- packages, as library units, in an architecture, in a generate statement and
-- in a process (LRM 4.9, 14.4.2.9). With w = 2, mi has v = 3 and s = 32, and
-- its ii has u = 4 and q = 432.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   constant a1 : integer = 432
-- CHECK-NEXT:   constant b1 : integer = 432
-- CHECK-NEXT:   constant a2 : integer = 1035
-- CHECK-NEXT:   constant b2 : integer = 1035
-- CHECK-NEXT:   constant a3 : integer = 1501
-- CHECK-NEXT:   constant b3 : integer = 1501
-- CHECK-NEXT:   constant a4 : integer = 1721
-- CHECK-NEXT:   constant b4 : integer = 1721
-- CHECK-NEXT:   constant a5 : integer = 872
-- CHECK-NEXT:   constant b5 : integer = 872
-- CHECK-NEXT:   constant a6 : integer = 5
-- CHECK-NEXT:   constant b6 : integer = 5
-- CHECK-NEXT:   signal s : arr
-- CHECK-NEXT:   constant u1 : integer = 72
-- CHECK-NEXT:   constant u2 : integer = 872
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant c1 : integer = 1139
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic ip : ?
-- CHECK-NEXT:       constant c2 : integer = 912
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant c1 : integer = 1270
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic ip : ?
-- CHECK-NEXT:       constant c2 : integer = 922
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant c4 : integer = 432
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package t is
  generic (w : natural; type el; function conv (x : el) return integer);
  type rec is record
    a : el;
    n : bit_vector(1 to w);
  end record;
  function top_f (x : el) return integer;
  package mid is
    generic (v : natural);
    constant s : natural := v * 10 + w;
    function f (x : el) return integer;
    package inner is
      generic (u : natural);
      constant q : natural := u * 100 + s;
      function g (x : el) return integer;
      type arr is array (1 to u) of rec;
    end package;
    package ii is new inner generic map (u => v + 1);
    constant r : natural := ii.q;
  end package;
  package mi is new mid generic map (v => w + 1);
  constant all_q : natural := mi.ii.q;
end package;
package body t is
  constant hidden : integer := 1000;
  function top_f (x : el) return integer is
  begin
    return conv(x) + hidden + mi.f(x);
  end function;
  package body mid is
    constant low : integer := s + 1;
    function f (x : el) return integer is
    begin
      return conv(x) + low;
    end function;
    package body inner is
      constant deep : integer := low + q;
      function g (x : el) return integer is
      begin
        return f(x) + deep + hidden;
      end function;
    end package body;
  end package body;
end package body;
package c is
  function id (x : integer) return integer;
end package;
package body c is
  function id (x : integer) return integer is begin return x; end function;
end package body;
package lib is new work.t generic map (w => 2, el => integer, conv => work.c.id);
package libm is new work.lib.mid generic map (v => 7);
package libi is new work.libm.inner generic map (u => 5);
entity top is
  generic (n : natural := 2);
end entity;
architecture a of top is
  package e is new work.t generic map (w => n, el => integer, conv => work.c.id);
  package em is new e.mid generic map (v => 7);
  package ei is new em.inner generic map (u => 5);
  constant a1 : integer := work.lib.all_q;
  constant b1 : integer := e.all_q;
  constant a2 : integer := work.lib.top_f(1);
  constant b2 : integer := e.top_f(1);
  constant a3 : integer := work.lib.mi.ii.g(3);
  constant b3 : integer := e.mi.ii.g(3);
  constant a4 : integer := work.libi.g(3);
  constant b4 : integer := ei.g(3);
  constant a5 : integer := work.libm.r;
  constant b5 : integer := em.r;
  constant a6 : integer := work.libi.arr'length;
  constant b6 : integer := ei.arr'length;
  signal s : ei.arr;
  use em.all;
  constant u1 : integer := em.s;
  constant u2 : integer := ii.q;
begin
  g : for i in 1 to 2 generate
    package gm is new e.mid generic map (v => i);
    package gi is new gm.inner generic map (u => i);
    constant c1 : integer := gi.g(i);
  begin
    b : block
      generic (package ip is new e.mid generic map (<>));
      generic map (ip => gm);
      package bi is new ip.inner generic map (u => 9);
      constant c2 : integer := bi.q;
    begin
    end block;
  end generate;
  p : process
    package pm is new e.mid generic map (v => 3);
    constant c4 : integer := pm.ii.q;
  begin
    assert c4 = 1 report integer'image(c4);
    wait;
  end process;
end architecture;
