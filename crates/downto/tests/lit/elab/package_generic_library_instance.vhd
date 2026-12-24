-- A generic package whose actual is a package instance of a library has the
-- values that instance has, its deferred constants and body included, as one
-- declared in the block: an open array generic takes its bounds from its
-- actual (LRM 5.3.2.2, 6.5.5, 14.3.3.5). A component passes the package on
-- to the entity it is bound to (11.7.2), by default or by the binding
-- indication of a configuration specification (7.3.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic w : positive = 4
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 6)
-- CHECK-NEXT:   signal s2 : bit_vector(0 to 400)
-- CHECK-NEXT:   u1: work.leaf(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic q : natural = 9
-- CHECK-NEXT:     signal l1 : bit_vector(0 to 2)
-- CHECK-NEXT:     signal l2 : bit_vector(0 to 9)
-- CHECK-NEXT:     signal l3 : r_t
-- CHECK-NEXT:     signal l3b : bit_vector(0 to 4)
-- CHECK-NEXT:     signal l4 : bit_vector(0 to 3)
-- CHECK-NEXT:     signal l5 : bit_vector(0 to 300)
-- CHECK-NEXT:     signal l6 : bit_vector(0 to 6)
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic q : natural = 6
-- CHECK-NEXT:     signal l1 : bit_vector(0 to 3)
-- CHECK-NEXT:     signal l2 : bit_vector(0 to 6)
-- CHECK-NEXT:     signal l3 : r_t
-- CHECK-NEXT:     signal l3b : bit_vector(0 to 6)
-- CHECK-NEXT:     signal l4 : bit_vector(0 to 4)
-- CHECK-NEXT:     signal l5 : bit_vector(0 to 400)
-- CHECK-NEXT:     signal l6 : bit_vector(0 to 6)
-- CHECK-NEXT:   c1: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic q : natural = 2
-- CHECK-NEXT:     signal l1 : bit_vector(0 to 2)
-- CHECK-NEXT:     signal l2 : bit_vector(0 to 9)
-- CHECK-NEXT:     signal l3 : r_t
-- CHECK-NEXT:     signal l3b : bit_vector(0 to 4)
-- CHECK-NEXT:     signal l4 : bit_vector(0 to 3)
-- CHECK-NEXT:     signal l5 : bit_vector(0 to 300)
-- CHECK-NEXT:     signal l6 : bit_vector(0 to 6)
-- CHECK-NEXT:   c2: work.leaf(a) [component other]
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic q : natural = 7
-- CHECK-NEXT:     signal l1 : bit_vector(0 to 2)
-- CHECK-NEXT:     signal l2 : bit_vector(0 to 9)
-- CHECK-NEXT:     signal l3 : r_t
-- CHECK-NEXT:     signal l3b : bit_vector(0 to 4)
-- CHECK-NEXT:     signal l4 : bit_vector(0 to 3)
-- CHECK-NEXT:     signal l5 : bit_vector(0 to 300)
-- CHECK-NEXT:     signal l6 : bit_vector(0 to 6)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pf is
  function dbl(n : natural) return natural;
end package;
package body pf is
  function dbl(n : natural) return natural is begin return 2 * n; end function;
end package body;
package g is
  generic (V : integer_vector; type t; function fn(n : natural) return natural);
  constant N : natural := V'length;
  constant S : natural;
  subtype r_t is bit_vector(0 to fn(N));
  package nest is
    constant A : natural := N + 1;
    constant B : natural;
  end package;
end package;
package body g is
  function sum return natural is
    variable s : natural := 0;
  begin
    for i in V'range loop s := s + V(i); end loop;
    return s;
  end function;
  package body nest is
    constant B : natural := A * 100;
  end package body;
  constant S : natural := sum;
end package body;

package lib is new work.g generic map (V => (1, 2, 3), t => bit, fn => work.pf.dbl);
use work.all;
entity leaf is
  generic (package P is new work.g generic map (<>); Q : natural := P.S);
end entity;
architecture a of leaf is
  signal l1 : bit_vector(0 to P.N);
  signal l2 : bit_vector(0 to P.S);
  signal l3 : P.r_t;
  signal l3b : bit_vector(P.r_t'range);
  signal l4 : bit_vector(0 to P.nest.A);
  signal l5 : bit_vector(0 to P.nest.B);
  signal l6 : bit_vector(0 to P.fn(3));
begin
end architecture;

entity top is
  generic (W : positive := 4);
end entity;
architecture a of top is
  package p1 is new work.g generic map (V => (W, W + 1), t => bit, fn => work.pf.dbl);
  component leaf is
    generic (package P is new work.g generic map (<>); Q : natural := 1);
  end component;
  component other is
    generic (N : natural);
  end component;
  for c2 : other use entity work.leaf(a) generic map (P => p1, Q => N);
  signal s1 : bit_vector(0 to work.lib.S);
  signal s2 : bit_vector(0 to work.lib.nest.B);
begin
  u1 : entity work.leaf generic map (P => p1);
  u2 : entity work.leaf generic map (P => work.lib);
  c1 : component leaf generic map (P => p1, Q => 2);
  c2 : component other generic map (N => 7);
end architecture;
