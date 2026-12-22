-- A direct entity instantiation names an architecture of the entity, or
-- takes the most recently analysed one (LRM 11.7.1, 7.3.3), and an entity
-- without an architecture body has no design entity to elaborate (14.5.4):
-- DT0430. The project has no analysis order, so without a policy an entity
-- with several architectures is DT0431, listing them (DT-02).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   ok_named: work.leaf(first)
-- CHECK-NEXT:     generic w : natural = 1
-- CHECK-NEXT:     constant which : natural = 1
-- CHECK-NEXT:   bad_named: not elaborated
-- CHECK-NEXT:   bad_bare: not elaborated
-- CHECK-NEXT:   choice: not elaborated
-- CHECK-NEXT: t.vhd:377..386: error[DT0430]: entity work.leaf has no architecture third (LRM 11.7.1) (in instance :top:bad_named)
-- CHECK-NEXT: t.vhd:415..424: error[DT0430]: entity work.bare has no architecture body (LRM 7.3.3, 14.5.4) (in instance :top:bad_bare)
-- CHECK-NEXT: t.vhd:444..453: error[DT0431]: entity work.leaf has architectures first, second; name one, since the most recently analysed one is not known here (LRM 7.3.3) (in instance :top:choice)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : natural := 1);
end entity;
architecture first of leaf is
  constant which : natural := 1;
begin
end architecture;
architecture second of leaf is
  constant which : natural := 2;
begin
end architecture;
entity bare is
end entity;
entity top is
end entity;
architecture rtl of top is
begin
  ok_named : entity work.leaf(first);
  bad_named : entity work.leaf(third);
  bad_bare : entity work.bare;
  choice : entity work.leaf;
end architecture;
