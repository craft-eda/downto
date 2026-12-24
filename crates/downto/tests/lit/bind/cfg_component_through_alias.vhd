-- An alias of a component denotes the component (LRM 6.6.1), so it can stand
-- for the component name of an instance, of a configuration specification and
-- of a component configuration (LRM 3.4.3, 7.3.1, 11.7.1), directly, through
-- another alias, or as a member of a package or of an instance of one. The
-- formals of the maps are those of the component, and a specification may
-- name it by another name than the instances do.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: i -> formal work.top(a).leaf.i@port
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  port (i : in bit := '0');
end entity;
architecture rtl of leaf is
begin
  b : block is
  begin
  end block;
end architecture;
package gp is
  generic (w : integer);
  component leaf is
    port (i : in bit := '0');
  end component;
  alias other is leaf;
end package;
package ip is new work.gp generic map (w => 1);
entity top is
end entity;
architecture a of top is
  component leaf is
    port (i : in bit := '0');
  end component;
  alias la is leaf;
  alias lb is la;
  signal s : bit;
  for u1 : la use entity work.leaf(rtl);
  for u2 : leaf use entity work.leaf(rtl) port map (i => i);
  for u6 : lb use entity work.leaf(rtl);
begin
  u1 : leaf;
  u2 : la port map (i => s);
  u3 : component lb port map (s);
  u4 : lb;
  u5 : work.ip.other port map (i => s);
  u6 : leaf;
end architecture;
configuration c of top is
  for a
    for u3, u4 : la
      for rtl
        for b
        end for;
      end for;
    end for;
  end for;
end configuration;
