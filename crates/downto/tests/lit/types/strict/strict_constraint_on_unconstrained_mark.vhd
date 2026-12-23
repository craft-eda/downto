-- Under --strict, subtypes formed by imposing a constraint on an
-- unconstrained type report nothing where a static expression is
-- required (LRM 9.4.2, 9.4.3, 5.1): an index constraint with an element
-- constraint (c, x3), a mark without a constraint of its own (w2), a
-- mark that names a resolution function only (sl), a range constraint on
-- a scalar subtype (n2), record constraints on an unconstrained record
-- type and an array of them (p4, a1), a constrained array definition
-- (t8, and the constant k of it), the element subtype a constraint gives
-- an unconstrained element (f3'element'element), and an access subtype,
-- which is static whatever constrains it (aps). An index constraint
-- (open) alone imposes no constraint (LRM 5.3.2.2), so uo is an
-- unconstrained subtype (LRM 5.1) and z is formed on it. A range given
-- by the RANGE attribute of a subtype is globally static whatever that
-- subtype is (f3'range; LRM 9.4.3).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.n : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
architecture a of e is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type rr is record f : bit_vector; h : u2; end record;
  type ar is array (natural range <>) of rr;
  type t8 is array (0 to 3) of bit_vector(7 downto 0);
  type ap is access u2;
  subtype c is u2(0 to 1)(3 downto 0);
  subtype w is bit_vector(7 downto 0);
  subtype w2 is w;
  subtype sl is std_logic_vector(7 downto 0);
  subtype n3 is natural range 0 to 3;
  subtype n2 is n3 range 1 to 2;
  subtype p4 is ar(0 to 1)(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype r1 is rr(f(3 downto 0), h(0 to 1)(7 downto 0));
  type a1 is array (0 to 1) of r1;
  subtype x3 is u3(0 to 0)(0 to 1)(3 downto 0);
  subtype d3 is u3(0 to 0)(0 to 1);
  subtype f3 is d3(open)(open)(3 downto 0);
  subtype apc is ap(0 to 1)(3 downto 0);
  subtype aps is apc(open)(open);
  subtype uo is u2(open);
  subtype z is uo(0 to 1)(3 downto 0);
  signal s : c;
  constant k : t8 := (others => x"00");
begin
  g1 : for i in f3'range generate
  end generate;
  g2 : if k(0) = x"00" generate
  end generate;
  process
    variable n : integer := 0;
  begin
    case n is
      when c'length => null;
      when s'length + 10 => null;
      when w2'length + 20 => null;
      when sl'length + 30 => null;
      when n2'high + 40 => null;
      when p4'length + 50 => null;
      when a1'length + 60 => null;
      when x3'element'element'length + 70 => null;
      when f3'element'element'length + 80 => null;
      when t8'length + t8'element'length + 90 => null;
      when boolean'pos(aps'(null) = null) + 100 => null;
      when z'length + 110 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
