-- The actual of a generic type is a subtype indication (LRM 6.5.7.2).
-- Parsed as a name, its groups after the type mark must form a
-- constraint as the declaration grammar reads one (LRM 5.3.2.1, 5.3.3):
-- an index constraint names no formal and holds open only alone, a
-- record constraint takes no constraint after it and holds only record
-- element names with their constraints. Each other form is DT0309, once,
-- at the first group that breaks the grammar, in package instantiations,
-- entity and component instances, configuration specifications and
-- the binding indications of configuration declarations; the formals of
-- its type are not judged, so no port left open is reported.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:567..589: error[DT0309]: the groups after the type mark form no constraint, as a record constraint takes no constraint after it, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:638..662: error[DT0309]: the groups after the type mark form no constraint, as open stands alone in its index constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:721..737: error[DT0309]: the groups after the type mark form no constraint, as open stands alone in its index constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:796..799: error[DT0309]: record type rec has no element h
-- CHECK-NEXT: t.vhd:903..925: error[DT0309]: the groups after the type mark form no constraint, as a record constraint takes no constraint after it, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1002..1003: error[DT0309]: the groups after the type mark form no constraint, as an index constraint names no formal, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1080..1096: error[DT0309]: the groups after the type mark form no constraint, as open stands alone in its index constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1177..1178: error[DT0309]: the groups after the type mark form no constraint, as each element of a record constraint is a record element name with its constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1245..1270: error[DT0309]: the groups after the type mark form no constraint, as a record constraint takes no constraint after it, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1336..1360: error[DT0309]: the groups after the type mark form no constraint, as open stands alone in its index constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1415..1437: error[DT0309]: the groups after the type mark form no constraint, as a record constraint takes no constraint after it, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1507..1530: error[DT0309]: the groups after the type mark form no constraint, as open stands alone in its index constraint, and the actual of a generic type is a subtype indication (LRM 5.3.2.1, 5.3.3, 6.5.7.2)
-- CHECK-NEXT: t.vhd:1888..1895: error[DT0309]: an index constraint needs an array type, and integer is an integer type
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (q : out t);
end entity;
architecture a of leaf is
begin
end architecture;
package gp is
  generic (type t);
end package;
entity top is
end entity;
architecture rtl of top is
  type rec is record
    f : bit_vector;
    g : bit_vector;
  end record;
  type m2 is array (natural range <>, natural range <>) of bit;
  function f (x : integer) return integer is
  begin
    return x;
  end function;
  component leafc is
    generic (type t);
    port (q : out t);
  end component;
  package p1 is new work.gp generic map (t => rec(f(0 to 1))(0 to 1));
  package p2 is new work.gp generic map (t => bit_vector(0 to 1, open));
  for c1 : leafc use entity work.leaf generic map (t => m2(open, 0 to 1));
  for c2 : leafc use entity work.leaf generic map (t => rec(h(0 to 1)));
  signal s1, s2, s3 : bit_vector(0 to 1);
begin
  u1 : entity work.leaf generic map (t => rec(f(0 to 1))(0 to 1)) port map (q => open);
  u2 : entity work.leaf generic map (t => bit_vector(x => 0 to 1)) port map (q => open);
  u3 : entity work.leaf generic map (t => m2(open, 0 to 1)) port map (q => open);
  u4 : entity work.leaf generic map (t => rec(f(0 to 1), 3)) port map (q => open);
  u5 : entity work.leaf generic map (t => rec(f(0 to 1))(g(0 to 1))) port map (q => open);
  u6 : entity work.leaf generic map (t => bit_vector(0 to 1, open)) port map (q => open);
  u7 : leafc generic map (t => rec(h(0 to 1))(0 to 1)) port map (q => open);
  u8 : entity work.leaf generic map (t => rec(f(0 to 1)(open, 0 to 1))) port map (q => open);
  c1 : leafc generic map (t => bit_vector(0 to 1)) port map (q => s1);
  c2 : leafc generic map (t => bit_vector(0 to 1)) port map (q => s2);
  c3 : leafc generic map (t => bit_vector(0 to 1)) port map (q => s3);
end architecture;
configuration cfg of top is
  for rtl
    for c3 : leafc
      use entity work.leaf generic map (t => integer(3));
    end for;
  end for;
end configuration;
