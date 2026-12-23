-- The groups after the type mark of a generic type actual that form a
-- constraint as the declaration grammar reads one (LRM 5.3.2.1, 5.3.3)
-- denote the subtype they constrain (LRM 6.5.7.2): an open index with an
-- open element, a record constraint whose element is open, and fully
-- constrained array and record subtypes, in package instantiations,
-- entity and component instances, configuration specifications and the
-- binding indications of configuration declarations.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: work.cfg configuration t.vhd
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
  type ok is array (natural range <>) of bit_vector;
  component leafc is
    generic (type t);
    port (q : out t);
  end component;
  package p1 is new work.gp generic map (t => ok(open)(open));
  package p2 is new work.gp generic map (t => rec(f(0 to 1), g(open)));
  for c1 : leafc use entity work.leaf generic map (t => m2(0 to 1, 0 to 1));
  for c2 : leafc use entity work.leaf generic map (t => rec(f(0 to 1), g(0 to 2)));
  signal s1 : m2(0 to 1, 0 to 1);
  signal s2 : rec(f(0 to 1), g(0 to 2));
  signal s3 : ok(0 to 1)(0 to 3);
  signal s4 : m2(0 to 1, 0 to 1);
  signal s5 : rec(f(0 to 1), g(0 to 2));
begin
  u1 : entity work.leaf generic map (t => ok(0 to 1)(0 to 3)) port map (q => s3);
  u2 : entity work.leaf generic map (t => m2(0 to 1, 0 to 1)) port map (q => s1);
  u3 : leafc generic map (t => rec(f(0 to 1), g(0 to 2))) port map (q => s2);
  c1 : leafc generic map (t => m2(0 to 1, 0 to 1)) port map (q => s4);
  c2 : leafc generic map (t => rec(f(0 to 1), g(0 to 2))) port map (q => s5);
end architecture;
configuration cfg of top is
  for rtl
    for u3 : leafc
      use entity work.leaf generic map (t => rec(f(0 to 1), g(0 to 2)));
    end for;
  end for;
end configuration;
