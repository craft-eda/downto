-- The actual of a generic type is a subtype indication (LRM 6.5.7.2), and
-- written as a name its groups are read as the declaration grammar reads a
-- constraint (5.3.2.1, 5.3.3): `(open)`, an element constraint after an
-- index constraint or `(open)`, and a record constraint whose element
-- names are names of the record's elements. Each gives the diagnostics the
-- same indication gives in a subtype declaration: none, but for an index
-- constraint on the element bit. In entity instances, component instances
-- and package instantiations alike; a port of a type left open takes the
-- index ranges of its actual, and one of mode out left open needs a fully
-- constrained subtype (DT0367, 6.5.6.3), so a partially constrained one,
-- as ok(0 to 1)(open), is reported too (LRM 5.1).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s3 : ok(0 to 1)(0 to 3)
-- CHECK-NEXT:   signal s6 : rec2
-- CHECK-NEXT:   signal s4 : bit_vector(0 to 3)
-- CHECK-NEXT:   u1: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ok(0 to 1)(0 to 3)
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u3: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit_vector(0 to 3)
-- CHECK-NEXT:   u4: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u5: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u6: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out rec2
-- CHECK-NEXT:   u7: unbound [component comp]
-- CHECK-NEXT: t.vhd:584..594: error[DT0309]: an index constraint needs an array type, and bit is an enumeration type
-- CHECK-NEXT: t.vhd:1108..1109: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1277..1278: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1331..1341: error[DT0309]: an index constraint needs an array type, and bit is an enumeration type
-- CHECK-NEXT: t.vhd:1516..1517: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package gp is
  generic (type t);
end package;
entity leaf is
  generic (type t);
  port (q : out t);
end entity;
architecture a of leaf is
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
end entity;
architecture rtl of top is
  type ok is array (natural range <>) of bit_vector;
  type rec2 is record
    f : bit_vector;
    g : bit;
  end record;
  subtype d1 is bit_vector(open);
  subtype d2 is std_ulogic_vector(open);
  subtype d3 is ok(open)(0 to 3);
  subtype d4 is ok(0 to 1)(open);
  subtype d5 is bit_vector(open)(0 to 1);
  subtype d6 is rec2(f(0 to 1));
  package p1 is new work.gp generic map (t => bit_vector(open));
  package p2 is new work.gp generic map (t => rec2(f(0 to 1)));
  component comp is
    generic (type t);
    port (q : out t);
  end component;
  signal s3 : ok(0 to 1)(0 to 3);
  signal s6 : rec2(f(0 to 1));
  signal s4 : bit_vector(0 to 3);
begin
  u1 : entity work.leaf generic map (t => ok(open)(0 to 3)) port map (q => s3);
  u2 : entity work.leaf generic map (t => ok(0 to 1)(open)) port map (q => open);
  u3 : entity work.leaf generic map (t => bit_vector(open)) port map (q => s4);
  u4 : entity work.leaf generic map (t => std_ulogic_vector(open)) port map (q => open);
  u5 : entity work.leaf generic map (t => bit_vector(open)(0 to 1)) port map (q => open);
  u6 : entity work.leaf generic map (t => rec2(f(0 to 1))) port map (q => s6);
  u7 : comp generic map (t => bit_vector(open)) port map (q => open);
end architecture;
