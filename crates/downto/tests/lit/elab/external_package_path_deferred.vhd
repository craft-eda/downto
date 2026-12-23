-- An external name whose package pathname denotes a deferred constant
-- denotes the constant of the full declaration, elaborated with the
-- package body before the hierarchy (LRM 4.8, 8.7, 14.2): its value
-- reaches a constant, a library package constant that reads the name, and
-- the generic defaults of the root, an entity and a component.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic t : integer = 7
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 8
-- CHECK-NEXT:     constant z : integer = 7
-- CHECK-NEXT:     external constant @work.px.k : integer -> @work.px.k
-- CHECK-NEXT:   c: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic g : integer = 9
-- CHECK-NEXT:     constant z : integer = 7
-- CHECK-NEXT:     external constant @work.px.k : integer -> @work.px.k
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package px is
  constant k : integer;
end package;
package body px is
  constant k : integer := 7;
end package body;
package pa is
  constant ka : integer := << constant @work.px.k : integer >>;
end package;
entity leaf is
  generic (g : integer := work.pa.ka + 1);
end entity;
architecture a of leaf is
  constant z : integer := << constant @work.px.k : integer >>;
begin
end architecture;
entity top is
  generic (t : integer := work.pa.ka);
end entity;
architecture rtl of top is
  component leaf is
    generic (g : integer := work.pa.ka + 2);
  end component;
begin
  u : entity work.leaf;
  c : component leaf;
end architecture;
