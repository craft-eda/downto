-- The actuals of a package instance are read when the instance is
-- elaborated (LRM 14.3.3, 14.4.2.9), so an alias of an external name among
-- them reads the object the name denotes, which must already be elaborated
-- (LRM 6.6.2, 14.2): in a block before the instance it is reported, in a
-- block after it not. The objects of such a package instance are unknown,
-- as its actuals are not evaluated in the hierarchy.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   first: block
-- CHECK-NEXT:     external constant .top.u.g : natural -> :top:u:g
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic g : natural = 3
-- CHECK-NEXT:   second: block
-- CHECK-NEXT:     external constant .top.u.g : natural -> :top:u:g
-- CHECK-NEXT: t.vhd:361..362: error[DT0465]: g at :top:u:g is not yet elaborated where alias a of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (w : natural);
  constant k : natural := w;
end package;
entity leaf is
  generic (g : natural := 3);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  first : block
    alias a is << constant .top.u.g : natural >>;
    package pi is new work.gp generic map (w => a + 1);
  begin
  end block;
  u : entity work.leaf;
  second : block
    alias a is << constant .top.u.g : natural >>;
    package pi is new work.gp generic map (w => a + 1);
  begin
  end block;
end architecture;
