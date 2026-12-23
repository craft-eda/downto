-- An actual of a generic type written as a name with parenthesised
-- groups, `bit_vector(0 to 3)` or `bit_vector(open)`, denotes the subtype
-- the groups constrain (LRM 6.5.7.2, 5.3.2.1), and the formals of that
-- type have it in the instance, in package instantiations, entity and
-- component instances alike (LRM 6.5.3). An aggregate with others takes
-- its index range only from a fully constrained one (DT0319; LRM 9.3.3.3
-- a), and a port of mode out left open needs one (DT0367; LRM 6.5.6.3).
-- An actual whose constraint does not fit (DT0309) denotes no subtype,
-- and the formals of its type are not judged.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:684..699: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:900..915: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:936..951: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:1128..1143: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:1164..1179: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:1332..1333: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1560..1570: error[DT0309]: bit_vector has 1 dimension, but the index constraint has 2 ranges
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t; constant c : t);
end;
entity sub is
  generic (type t; constant c : t);
  port (p : in t);
end;
architecture a of sub is
begin
end;
entity so is
  generic (type t);
  port (q : out t);
end;
architecture a of so is
begin
end;
entity top is
end;
architecture a of top is
  type rec is record
    f : bit_vector;
  end record;
  component comp is
    generic (type t; constant c : t);
    port (p : in t);
  end component;
  -- Written as names, the actuals give the subtype with its constraint.
  package p1 is new work.gp generic map (t => bit_vector(0 to 3), c => (others => '1'));
  package p2 is new work.gp generic map (t => bit_vector(open), c => (others => '1'));
begin
  u1 : entity work.sub
    generic map (t => bit_vector(0 to 3), c => (others => '0'))
    port map (p => (others => '0'));
  u2 : entity work.sub
    generic map (t => bit_vector(open), c => (others => '0'))
    port map (p => (others => '0'));
  u3 : comp
    generic map (t => bit_vector(3 downto 0), c => (others => '0'))
    port map (p => (others => '0'));
  u4 : comp
    generic map (t => bit_vector(open), c => (others => '0'))
    port map (p => (others => '0'));
  o1 : entity work.so generic map (t => bit_vector(0 to 3)) port map (q => open);
  o2 : entity work.so generic map (t => bit_vector(open)) port map (q => open);
  o3 : entity work.so generic map (t => rec(f(0 to 1))) port map (q => open);
  -- An actual whose constraint does not fit denotes no subtype: its
  -- formals are not judged.
  o4 : entity work.so generic map (t => bit_vector(0 to 1, 0 to 1)) port map (q => open);
end;
